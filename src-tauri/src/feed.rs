//! What the lights are fed: the colours of the song, whether it is playing,
//! and the beat. The event names and shapes must match `src/lib/events.ts`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use app_core::{
    audio::{AudioTap, BeatDetector, BeatFrame},
    displays::any_light_wanted,
    media::Session,
    icon::IconBeat,
    palette::{Palette, PaletteFollower},
    power::{is_calm, showing, IconMode},
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::{icon, now_ms, overlays, power_facts, MediaState, SettingsState};

const PALETTE_EVENT: &str = "light:palette";
const PLAYING_EVENT: &str = "light:playing";
const CALM_EVENT: &str = "light:calm";
const BEAT_EVENT: &str = "light:beat";

/// In calm the lights draw 30 times a second, so more beat events than that
/// would be work for nothing.
const CALM_BEAT_GAP: Duration = Duration::from_millis(30);

pub struct Feed {
    tap: Box<dyn AudioTap + Send + Sync>,
    now: Mutex<Now>,
    /// Shared with the beat thread, which sends less in calm.
    calm: Arc<AtomicBool>,
}

struct Now {
    colours: PaletteFollower,
    playing: bool,
    /// The id of the session whose audio is being listened to.
    listening_to: Option<String>,
}

/// What a light needs to know when it opens.
#[derive(Clone, Serialize)]
pub struct LightState {
    palette: Palette,
    playing: bool,
    calm: bool,
}

impl Feed {
    pub fn new(tap: Box<dyn AudioTap + Send + Sync>) -> Feed {
        Feed {
            tap,
            now: Mutex::new(Now {
                colours: PaletteFollower::new(),
                playing: false,
                listening_to: None,
            }),
            calm: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// Asked by each light once, as it opens. Answered off the main thread, which
/// must never wait for a lock.
#[tauri::command(async)]
pub fn light_state(feed: tauri::State<'_, Feed>) -> LightState {
    let now = feed.now.lock().unwrap_or_else(|e| e.into_inner());
    LightState {
        palette: now.colours.palette(),
        playing: now.playing,
        calm: feed.calm.load(Ordering::Relaxed),
    }
}

/// The colours of the song, for the icon.
pub fn palette(app: &AppHandle) -> Palette {
    let feed = app.state::<Feed>();
    let now = feed.now.lock().unwrap_or_else(|e| e.into_inner());
    now.colours.palette()
}

/// Brings the colours, the playing flag, calm and the audio tap in line with
/// the state. Call after every change to the media state, the settings or the
/// power facts, and when the app goes idle, off the main thread: starting and stopping the tap waits on its
/// capture thread.
pub fn sync(app: &AppHandle) {
    let time = now_ms(app);
    let (followed, listen_to): (Option<Session>, Option<Session>) = app
        .state::<MediaState>()
        .0
        .lock()
        .map(|state| (state.followed().cloned(), state.listen_to(time).cloned()))
        .unwrap_or_default();
    let playing = followed.as_ref().is_some_and(|session| session.playing);

    // Asking about the displays waits for the main thread, and the main thread
    // may at that moment be waiting for the lock taken below (a light that has
    // just opened asks for its state there). So everything that needs the main
    // thread is asked first, with no lock held.
    let settings = app.state::<SettingsState>().0.lock().map(|s| s.clone()).unwrap_or_default();
    let facts = power_facts(app);
    let displays = showing(&overlays::connected_displays(app), &facts, &settings);
    let beating_icon = icon::mode_now(app) == IconMode::Beating;

    let feed = app.state::<Feed>();
    let mut now = feed.now.lock().unwrap_or_else(|e| e.into_inner());

    if let Some(palette) = now.colours.follow(followed.as_ref()) {
        let _ = app.emit(PALETTE_EVENT, palette);
    }
    if now.playing != playing {
        now.playing = playing;
        let _ = app.emit(PLAYING_EVENT, playing);
    }

    let calm = is_calm(&facts, &settings);
    if feed.calm.swap(calm, Ordering::Relaxed) != calm {
        let _ = app.emit(CALM_EVENT, calm);
    }

    // The listening carries on through a short pause and stops when the app
    // goes idle. With every light switched off, or stepped aside for something
    // full screen, only a beating icon is left to listen for.
    let lights = any_light_wanted(&displays, &settings, true);
    let wanted = listen_to.as_ref().filter(|_| lights || beating_icon);
    if now.listening_to.as_deref() != wanted.map(|session| session.id.as_str()) {
        feed.tap.stop();
        now.listening_to = wanted.map(|session| session.id.clone());
        if let Some(session) = wanted {
            listen(app, feed.tap.as_ref(), session, feed.calm.clone());
        }
    }
}

/// Starts the tap on the session's app and a thread that turns what it hears
/// into beat events. The thread ends by itself when the tap stops.
fn listen(
    app: &AppHandle,
    tap: &(dyn AudioTap + Send + Sync),
    session: &Session,
    calm: Arc<AtomicBool>,
) {
    let (tx, rx) = mpsc::channel::<Vec<f32>>();
    let rate = match tap.start(tap.process_for(session), tx) {
        Ok(rate) => rate,
        Err(error) => {
            eprintln!("could not listen to the music: {error}");
            return;
        }
    };
    let app = app.clone();
    let spawned = std::thread::Builder::new().name("beat".into()).spawn(move || {
        let mut detector = BeatDetector::new(rate);
        let mut silent = false;
        let mut sent_at: Option<Instant> = None;
        let mut ring = IconBeat::new();
        for samples in rx {
            let frames = detector.push(&samples);
            // The icon's ring takes every frame and asks for a drawing rarely.
            for frame in &frames {
                if let Some(step) = ring.push(*frame) {
                    icon::beat(&app, step);
                }
            }
            let Some(last) = frames.last() else {
                continue;
            };
            // Several frames can arrive at once; the lights only need the
            // latest loudness and whether a beat landed among them.
            let mut frame = BeatFrame {
                level: last.level,
                onset: frames.iter().any(|frame| frame.onset),
            };
            // Calm lights follow loudness only, and half as often.
            if calm.load(Ordering::Relaxed) {
                if sent_at.is_some_and(|at| at.elapsed() < CALM_BEAT_GAP) {
                    continue;
                }
                frame.onset = false;
            }
            // One silent frame tells the lights to settle; more would be work for nothing.
            let quiet = frame.level == 0.0 && !frame.onset;
            if !(quiet && silent) {
                let _ = app.emit(BEAT_EVENT, frame);
                sent_at = Some(Instant::now());
            }
            silent = quiet;
        }
    });
    if let Err(error) = spawned {
        eprintln!("could not start the beat thread: {error}");
    }
}
