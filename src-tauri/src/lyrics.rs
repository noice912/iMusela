//! The words of the song: asks for them once when the song changes, keeps
//! track of where the song is, and tells the lyrics page. The event names and
//! shapes must match `src/lib/events.ts`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use app_core::settings::LyricsSide;
use app_core::lyrics::{
    clock::PlayClock,
    lrclib::Lrclib,
    shelf::{Shelf, Want},
    Line, LyricsSource, Song,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::{now_ms, MediaState, SettingsState, Wake, Waker};

const LINES_EVENT: &str = "lyrics:lines";
const CLOCK_EVENT: &str = "lyrics:clock";
const LOOK_EVENT: &str = "lyrics:look";

/// How long a song must stay before its lyrics are asked for, so that
/// skipping through songs does not ask about every one of them.
const SETTLE: Duration = Duration::from_millis(400);

type Source = Arc<dyn LyricsSource + Send + Sync>;

#[derive(Default)]
pub struct Lyrics {
    now: Mutex<Now>,
    /// Made the first time lyrics are asked for, so an idle app holds nothing.
    source: OnceLock<Source>,
    /// Whether the lines last sent were masked for safe mode, so switching it
    /// sends them again.
    masked: AtomicBool,
    /// How far the song's lyrics were nudged with [ and ] on the big screen.
    nudge: Mutex<Nudge>,
}

/// A nudge to the song's lyrics, remembered for that song.
#[derive(Default)]
struct Nudge {
    /// The song's [`app_core::lyrics::song_key`]; empty until its lyrics came.
    key: String,
    offset_ms: i64,
}

/// Lyrics nudges are kept for years: they are only ever a number.
const NUDGES_KEPT: Duration = Duration::from_secs(10 * 365 * 24 * 60 * 60);

impl Lyrics {
    fn offset_ms(&self) -> i64 {
        self.nudge.lock().map(|nudge| nudge.offset_ms).unwrap_or(0)
    }
}

/// The lines as they are shown: moved by the song's nudge, and in safe mode
/// with swearing masked.
fn shown(lines: &[Line], safe: bool, offset_ms: i64) -> Vec<Line> {
    let lines = app_core::lyrics::shifted(lines, offset_ms);
    if !safe {
        return lines;
    }
    lines.into_iter().map(|line| Line { at_ms: line.at_ms, text: app_core::safe::masked(&line.text) }).collect()
}

#[derive(Default)]
struct Now {
    shelf: Shelf,
    clock: PlayClock,
}

/// Where the song is at the moment this is sent, and whether it is moving.
#[derive(Clone, Serialize)]
pub struct ClockState {
    position_ms: u64,
    playing: bool,
}

/// What the lyrics page needs to know when it opens.
#[derive(Clone, Serialize)]
pub struct LyricsState {
    lines: Vec<Line>,
    /// The size and side chosen in the tray.
    look: LyricsLook,
    position_ms: u64,
    playing: bool,
}

/// Asked by the lyrics page once, as it opens. Answered off the main thread,
/// which must never wait for a lock.
#[tauri::command(async)]
pub fn lyrics_state(app: AppHandle, lyrics: tauri::State<'_, Lyrics>) -> LyricsState {
    let now = lyrics.now.lock().unwrap_or_else(|e| e.into_inner());
    LyricsState {
        lines: shown(now.shelf.lines(), crate::safe_mode(&app), lyrics.offset_ms()),
        look: lyrics_look(&app),
        position_ms: now.clock.position(now_ms(&app)),
        playing: now.clock.playing(),
    }
}

/// Moves the song's lyrics `by_ms` later (or earlier, when less than nothing),
/// or with `reset` back to their own timing, and remembers it for the song.
/// Answers how far they are moved now, or nothing when there are no lyrics.
#[tauri::command(async)]
pub fn nudge_lyrics(
    app: AppHandle,
    lyrics: tauri::State<'_, Lyrics>,
    by_ms: i64,
    reset: Option<bool>,
) -> Option<i64> {
    let lines = lyrics.now.lock().map(|now| now.shelf.lines().to_vec()).unwrap_or_default();
    let (key, offset_ms) = {
        let mut nudge = lyrics.nudge.lock().ok()?;
        if nudge.key.is_empty() || lines.is_empty() {
            return None;
        }
        nudge.offset_ms =
            if reset == Some(true) { 0 } else { app_core::lyrics::nudged(nudge.offset_ms, by_ms) };
        (nudge.key.clone(), nudge.offset_ms)
    };
    if !from_file() {
        crate::cache::put("lyrics-nudge", &key, &offset_ms);
    }
    let _ = app.emit(LINES_EVENT, shown(&lines, crate::safe_mode(&app), offset_ms));
    Some(offset_ms)
}

/// The lyrics page is done arranging: its window lets every click through again.
#[tauri::command]
pub fn lyrics_arranged(app: AppHandle) {
    crate::overlays::arrange_lyrics(&app, false);
}

/// How the lyrics on the desktop look, as chosen in the tray.
#[derive(Clone, Serialize)]
pub struct LyricsLook {
    /// How many times the medium size the lines are drawn.
    scale: f32,
    /// "left", "middle" or "right".
    side: LyricsSide,
    /// How many lines are shown, 1 to 3.
    lines: u8,
    /// They go while the music is paused (otherwise they dim).
    hide_paused: bool,
    /// Safe mode is on, so grown-up words get no emoji.
    safe: bool,
}

fn lyrics_look(app: &AppHandle) -> LyricsLook {
    let (size, side, lines, hide_paused) = app
        .state::<SettingsState>()
        .0
        .lock()
        .map(|s| (s.lyrics_size, s.lyrics_side, s.lyrics_lines, s.lyrics_hide_paused))
        .unwrap_or_default();
    let safe = crate::safe_mode(app);
    LyricsLook { scale: size.scale(), side, lines: lines.count(), hide_paused, safe }
}

/// Tells the lyrics window how to look, after a choice in the settings.
pub fn tell_look(app: &AppHandle) {
    let _ = app.emit(LOOK_EVENT, lyrics_look(app));
}

/// Whether there are lines to show, and whether an answer is still on its way.
pub fn status(app: &AppHandle) -> (bool, bool) {
    let lyrics = app.state::<Lyrics>();
    let now = lyrics.now.lock().unwrap_or_else(|e| e.into_inner());
    (!now.shelf.lines().is_empty(), now.shelf.waiting())
}

/// Brings the lyrics and the song's clock in line with the state. Call after
/// every change to the media state or the settings, off the main thread.
pub fn sync(app: &AppHandle) {
    let time = now_ms(app);
    let (followed, active) = app
        .state::<MediaState>()
        .0
        .lock()
        // A paused player is not followed any more, but its song is still the song.
        .map(|state| (state.current().cloned(), state.is_active(time)))
        .unwrap_or_default();
    // The big screen shows the lyrics too, even with their own window switched off.
    let on = app.state::<SettingsState>().0.lock().map(|s| s.lyrics_on).unwrap_or(false)
        || crate::link::big_screen_anywhere();
    // Switched off, the lyrics follow nothing: no asking, no clock.
    let followed = followed.filter(|_| on);
    // The DJ talking between songs has no words to look up.
    let song = followed
        .as_ref()
        .filter(|session| !session.dj_talking())
        .and_then(|s| s.track.as_ref())
        .and_then(Song::from_track);

    let lyrics = app.state::<Lyrics>();
    let (want, tick) = {
        let mut now = lyrics.now.lock().unwrap_or_else(|e| e.into_inner());
        // A song that is not playing is not asked about. Lyrics already held
        // stay through a pause, so resuming does not ask again.
        let wanted = song.clone().filter(|song| active || now.shelf.is_for(song));
        let want = now.shelf.want(wanted);
        let moved = now.clock.observe(followed.as_ref(), time, wall_ms());
        let tick = moved.then(|| ClockState {
            position_ms: now.clock.position(time),
            playing: now.clock.playing(),
        });
        (want, tick)
    };

    if !matches!(want, Want::Same) {
        if let Ok(mut nudge) = lyrics.nudge.lock() {
            *nudge = Nudge::default();
        }
    }
    match (want, song) {
        (Want::Ask(ticket), Some(song)) => {
            let _ = app.emit(LINES_EVENT, Vec::<Line>::new());
            ask(app, song, ticket);
        }
        (Want::Ask(_), None) | (Want::Cleared, _) => {
            let _ = app.emit(LINES_EVENT, Vec::<Line>::new());
        }
        (Want::Same, _) => {
            // Safe mode switched: the same lines again, masked or not.
            let safe = crate::safe_mode(app);
            if lyrics.masked.swap(safe, Ordering::Relaxed) != safe {
                let offset_ms = lyrics.offset_ms();
                let lines =
                    lyrics.now.lock().map(|now| shown(now.shelf.lines(), safe, offset_ms)).unwrap_or_default();
                let _ = app.emit(LINES_EVENT, lines);
            }
        }
    }
    if let Some(tick) = tick {
        let _ = app.emit(CLOCK_EVENT, tick);
    }
}

/// Asks for the song's lyrics on a thread of its own and hands the answer in,
/// unless the song has changed by then.
fn ask(app: &AppHandle, song: Song, ticket: u64) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(SETTLE);
        let lyrics = app.state::<Lyrics>();
        let still_wanted =
            lyrics.now.lock().map(|now| now.shelf.still_wanted(ticket)).unwrap_or(false);
        if !still_wanted {
            return;
        }
        let deeper =
            app.state::<SettingsState>().0.lock().map(|s| s.lyrics_deeper).unwrap_or(true);
        let song_key = app_core::lyrics::song_key(&song);
        let key = format!("{song_key}|{deeper}");
        // Lyrics found are kept for months; "none" only for a few days, as
        // LRCLIB keeps growing. A test reading lyrics from a file skips it.
        let use_cache = !from_file();
        let cached = use_cache
            .then(|| {
                crate::cache::get::<Vec<Line>>("lyrics", &key, 90 * crate::cache::DAY)
                    .filter(|lines| !lines.is_empty())
                    .or_else(|| crate::cache::get("lyrics", &key, 3 * crate::cache::DAY))
            })
            .flatten();
        let lines = match cached {
            Some(lines) => lines,
            None => match lyrics.source.get_or_init(source).find(&song, deeper) {
                Ok(lines) => {
                    if use_cache {
                        crate::cache::put("lyrics", &key, &lines);
                    }
                    lines
                }
                Err(error) => {
                    eprintln!("could not get lyrics: {error}");
                    Vec::new()
                }
            },
        };
        #[cfg(debug_assertions)]
        eprintln!("lyrics: {} lines for \"{}\"", lines.len(), song.title);

        let kept = lyrics
            .now
            .lock()
            .map(|mut now| now.shelf.answer(ticket, lines.clone()))
            .unwrap_or(false);
        if !kept {
            return;
        }
        // A nudge made to this song before comes back with it.
        let offset_ms = if use_cache { crate::cache::get("lyrics-nudge", &song_key, NUDGES_KEPT).unwrap_or(0) } else { 0 };
        if let Ok(mut nudge) = lyrics.nudge.lock() {
            *nudge = Nudge { key: song_key, offset_ms };
        }
        let safe = crate::safe_mode(&app);
        lyrics.masked.store(safe, Ordering::Relaxed);
        let _ = app.emit(LINES_EVENT, shown(&lines, safe, offset_ms));
        // The lyrics window opens, or stops waiting, on the thread that keeps
        // the windows in line.
        if let Ok(waker) = app.state::<Waker>().0.lock() {
            let _ = waker.send(Wake::Look);
        }
    });
}

/// How often the pages are told where the song is, while it plays with lines
/// to show and lyrics in step is on.
const STEP_EVERY: Duration = Duration::from_secs(1);

/// Keeps the lyrics in step: while a song with lyrics plays, tells the pages
/// where it is every second, so a page whose timers Windows slowed (it does,
/// for windows it thinks are out of sight) puts itself right within a second.
/// Between songs and with the music paused it only looks, once a second.
pub fn keep_in_step(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(STEP_EVERY);
        let on = app.state::<SettingsState>().0.lock().map(|s| s.lyrics_sync).unwrap_or(true);
        if !on {
            continue;
        }
        let lyrics = app.state::<Lyrics>();
        let tick = {
            let now = lyrics.now.lock().unwrap_or_else(|e| e.into_inner());
            (now.clock.playing() && !now.shelf.lines().is_empty())
                .then(|| ClockState { position_ms: now.clock.position(now_ms(&app)), playing: true })
        };
        if let Some(tick) = tick {
            let _ = app.emit(CLOCK_EVENT, tick);
        }
    });
}

/// Whether a debug build is reading lyrics from a file (and so not from the cache).
fn from_file() -> bool {
    cfg!(debug_assertions) && std::env::var_os("APP_LYRICS_FILE").is_some()
}

/// Where lyrics come from: LRCLIB. A debug build reads them from the file
/// named in `APP_LYRICS_FILE` instead, for testing without the internet.
fn source() -> Source {
    #[cfg(debug_assertions)]
    if let Some(path) = std::env::var_os("APP_LYRICS_FILE") {
        return Arc::new(FileSource(path.into()));
    }
    Arc::new(Lrclib::new())
}

#[cfg(debug_assertions)]
struct FileSource(std::path::PathBuf);

#[cfg(debug_assertions)]
impl LyricsSource for FileSource {
    fn find(&self, _song: &Song, _deeper: bool) -> Result<Vec<Line>, String> {
        let text = std::fs::read_to_string(&self.0).map_err(|error| error.to_string())?;
        Ok(app_core::lyrics::lrc::parse(&text))
    }
}

/// The time of day in milliseconds since 1970, the count players stamp their
/// reports with.
pub(crate) fn wall_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64)
}
