//! The words of the song: asks for them once when the song changes, keeps
//! track of where the song is, and tells the lyrics page. The event names and
//! shapes must match `src/lib/events.ts`.

use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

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

/// How long a song must stay before its lyrics are asked for, so that
/// skipping through songs does not ask about every one of them.
const SETTLE: Duration = Duration::from_millis(400);

type Source = Arc<dyn LyricsSource + Send + Sync>;

#[derive(Default)]
pub struct Lyrics {
    now: Mutex<Now>,
    /// Made the first time lyrics are asked for, so an idle app holds nothing.
    source: OnceLock<Source>,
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
    position_ms: u64,
    playing: bool,
}

/// Asked by the lyrics page once, as it opens. Answered off the main thread,
/// which must never wait for a lock.
#[tauri::command(async)]
pub fn lyrics_state(app: AppHandle, lyrics: tauri::State<'_, Lyrics>) -> LyricsState {
    let now = lyrics.now.lock().unwrap_or_else(|e| e.into_inner());
    LyricsState {
        lines: now.shelf.lines().to_vec(),
        position_ms: now.clock.position(now_ms(&app)),
        playing: now.clock.playing(),
    }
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
        || crate::overlays::stage_showing();
    // Switched off, the lyrics follow nothing: no asking, no clock.
    let followed = followed.filter(|_| on);
    let song = followed.as_ref().and_then(|s| s.track.as_ref()).and_then(Song::from_track);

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

    match (want, song) {
        (Want::Ask(ticket), Some(song)) => {
            let _ = app.emit(LINES_EVENT, Vec::<Line>::new());
            ask(app, song, ticket);
        }
        (Want::Ask(_), None) | (Want::Cleared, _) => {
            let _ = app.emit(LINES_EVENT, Vec::<Line>::new());
        }
        (Want::Same, _) => {}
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
        let lines = lyrics.source.get_or_init(source).find(&song, deeper).unwrap_or_else(|error| {
            eprintln!("could not get lyrics: {error}");
            Vec::new()
        });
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
        let _ = app.emit(LINES_EVENT, lines);
        // The lyrics window opens, or stops waiting, on the thread that keeps
        // the windows in line.
        if let Ok(waker) = app.state::<Waker>().0.lock() {
            let _ = waker.send(Wake::Look);
        }
    });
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
