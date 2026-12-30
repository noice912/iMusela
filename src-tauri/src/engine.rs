//! The in-app player: a window of the app's own, never shown, in which
//! YouTube's embedded player plays a song's video with its sound (see
//! `app_core::inapp` and the page in src/engine). It is built the first time
//! a song is played in iMusela and stays, empty, until the app closes. It
//! plays a list (a playlist, an album) one song after another.

use std::sync::Mutex;

use app_core::inapp::{self, Back, InAppReport, Queue, QueuedSong};
use app_core::media::{Command, Session};
use app_core::net::Web;
use app_core::pool::PoolError;
use app_core::video::song_videos;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::ForThisSystem as _;
use crate::{lyrics::wall_ms, Wake, Waker};

const LABEL: &str = "engine";
/// How many of a song's videos are tried before it is given up.
const MOST_VIDEOS: usize = 5;
/// How many songs of a list in a row may have no video before the list stops.
const MOST_MISSING: usize = 5;

#[derive(Default)]
pub struct Engine(Mutex<Inner>);

#[derive(Default)]
struct Inner {
    /// The song to play once the page is there to take it.
    waiting: Option<EngineSong>,
    /// The page has asked for its song, so it hears what it is told.
    ready: bool,
    /// What the page last said about its song.
    report: Option<InAppReport>,
    /// The song's Spotify id and the videos the pool gave for it, to tell
    /// the pool of one that would not play.
    from_pool: Option<(String, Vec<String>)>,
    /// The list being played, and where in it.
    queue: Queue,
}

/// A song for the page to play: its videos on YouTube, best first.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineSong {
    ids: Vec<String>,
    title: String,
    artist: String,
    album: String,
    duration_ms: Option<u64>,
    /// A test copy never makes a sound.
    muted: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct EngineCommand {
    name: String,
    position_ms: Option<u64>,
}

/// The song's videos from the pool, when signed in to it and the song's
/// Spotify id is known; empty otherwise.
fn pool_videos(app: &AppHandle, song: &QueuedSong) -> Vec<String> {
    let (Some(id), Some(pool)) = (song.spotify_id.as_deref(), crate::pool::client(app)) else {
        return Vec::new();
    };
    match pool.videos(id, &song.title, &song.artist, song.duration_ms) {
        Ok(ids) => ids,
        Err(PoolError::SignedOut) => {
            crate::pool::signed_out(app);
            Vec::new()
        }
        Err(error) => {
            eprintln!("could not ask the pool for the song's video: {error:?}");
            Vec::new()
        }
    }
}

/// Plays `songs` in iMusela, one after another, starting at `at`. Looks for
/// the first one's videos, so not for the main thread. An error says, in a
/// few words, why it cannot play.
pub fn play_list(app: &AppHandle, songs: Vec<QueuedSong>, at: usize) -> Result<(), String> {
    let queue = Queue::new(songs, at);
    let first = queue.current().cloned().ok_or("There is nothing to play.")?;
    if let Ok(mut inner) = app.state::<Engine>().0.lock() {
        inner.queue = queue;
    }
    start(app, &first)
}

/// Plays the one song in iMusela.
pub fn play(app: &AppHandle, song: QueuedSong) -> Result<(), String> {
    play_list(app, vec![song], 0)
}

/// Finds the song's videos (the pool's when signed in to it, else the first
/// found on YouTube) and hands them to the page.
fn start(app: &AppHandle, song: &QueuedSong) -> Result<(), String> {
    let from_pool = pool_videos(app, song);
    let ids = if from_pool.is_empty() {
        song_videos(&Web::new(), &song.title, &song.artist, MOST_VIDEOS).map_err(|error| {
            eprintln!("could not find the song's videos: {error}");
            "YouTube could not be reached.".to_string()
        })?
    } else {
        from_pool.clone()
    };
    if ids.is_empty() {
        return Err("No video of that song was found.".into());
    }
    let playing = EngineSong {
        ids,
        title: song.title.clone(),
        artist: song.artist.clone(),
        album: song.album.clone(),
        duration_ms: song.duration_ms,
        muted: cfg!(debug_assertions),
    };
    let ready = {
        let engine = app.state::<Engine>();
        let mut inner = engine.0.lock().map_err(|_| "The player is not ready.".to_string())?;
        inner.from_pool = song.spotify_id.clone().filter(|_| !from_pool.is_empty()).map(|id| (id, from_pool));
        if !inner.ready {
            inner.waiting = Some(playing.clone());
        }
        inner.ready
    };
    if ready {
        app.emit_to(LABEL, "engine:play", playing).map_err(|error| {
            eprintln!("could not tell the player: {error}");
            "The player is not ready.".to_string()
        })?;
    } else if app.get_webview_window(LABEL).is_none() {
        build(app)?;
    }
    Ok(())
}

/// Moves on to the next song of the list, skipping songs without a video;
/// false at the end of the list. Not for the main thread.
fn go_on(app: &AppHandle) -> bool {
    for _ in 0..MOST_MISSING {
        let next = app.state::<Engine>().0.lock().ok().and_then(|mut inner| inner.queue.advance());
        let Some(next) = next else {
            return false;
        };
        match start(app, &next) {
            Ok(()) => return true,
            Err(said) => eprintln!("skipping \"{}\": {said}", next.title),
        }
    }
    false
}

fn build(app: &AppHandle) -> Result<(), String> {
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("engine/index.html".into()))
        .title("iMusela")
        .inner_size(320.0, 180.0)
        .visible(false)
        .focused(false)
        .skip_taskbar(true)
        .additional_browser_args(crate::BROWSER_ARGS)
        .for_this_system()
        .build()
        .map(|_| ())
        .map_err(|error| {
            eprintln!("could not open the player: {error}");
            "The player could not be opened.".to_string()
        })
}

/// Whether the session with this id plays in iMusela.
pub fn is_engine(id: &str) -> bool {
    inapp::is_engine(id)
}

fn tell_page(app: &AppHandle, name: &str, position_ms: Option<u64>) {
    let said = EngineCommand { name: name.to_string(), position_ms };
    if let Err(error) = app.emit_to(LABEL, "engine:command", said) {
        eprintln!("could not press {name}: {error}");
    }
}

/// Where in its song the page is now, as it last said.
fn position_now(inner: &Inner) -> u64 {
    inner.report.as_ref().map_or(0, |report| {
        let since = if report.playing { wall_ms().saturating_sub(report.stamp_ms) } else { 0 };
        report.position_ms + since
    })
}

/// A button of the player. Next and previous move through the list, on a
/// thread of their own (finding a song's video takes a moment); the rest go
/// to the page.
pub fn command(app: &AppHandle, command: Command) {
    match command {
        Command::Next => {
            let app = app.clone();
            std::thread::spawn(move || {
                if !go_on(&app) {
                    // The end of the list: the song stops.
                    tell_page(&app, "next", None);
                }
            });
        }
        Command::Previous => {
            let back = app.state::<Engine>().0.lock().ok().map(|mut inner| {
                let at = position_now(&inner);
                inner.queue.back(at)
            });
            match back {
                Some(Back::Song(song)) => {
                    let app = app.clone();
                    std::thread::spawn(move || {
                        if let Err(said) = start(&app, &song) {
                            eprintln!("could not go back to \"{}\": {said}", song.title);
                        }
                    });
                }
                _ => tell_page(app, "previous", None),
            }
        }
        Command::Play => tell_page(app, "play", None),
        Command::Pause => tell_page(app, "pause", None),
        Command::Toggle => tell_page(app, "toggle", None),
        Command::Seek(at) => tell_page(app, "seek", Some(at)),
    }
}

/// The sessions, with what plays in iMusela after them.
pub fn fold(app: &AppHandle, sessions: Vec<Session>) -> Vec<Session> {
    let report = app.state::<Engine>().0.lock().ok().and_then(|inner| inner.report.clone());
    inapp::fold(sessions, report.as_ref())
}

/// Asked by the page as it opens: the song waiting for it, if any.
#[tauri::command]
pub fn engine_ready(engine: tauri::State<'_, Engine>) -> Option<EngineSong> {
    let mut inner = engine.0.lock().ok()?;
    inner.ready = true;
    inner.waiting.take()
}

/// The page skipped video `id`, which would not play outside YouTube: the
/// pool, if it gave it, is told, so it gives a backup next time.
#[tauri::command]
pub fn engine_skipped(app: AppHandle, engine: tauri::State<'_, Engine>, id: String) {
    let song = engine.0.lock().ok().and_then(|inner| inner.from_pool.clone());
    let Some((song, _)) = song.filter(|(_, videos)| videos.contains(&id)) else {
        return;
    };
    std::thread::spawn(move || {
        if let Some(pool) = crate::pool::client(&app) {
            if let Err(error) = pool.report_bad(&song, &id) {
                eprintln!("could not tell the pool of a video that would not play: {error:?}");
            }
        }
    });
}

/// The page says where its song is; nothing when none of its videos would
/// play. A song that has ended, or would not play, gives way to the next of
/// the list.
#[tauri::command]
pub fn engine_report(app: AppHandle, engine: tauri::State<'_, Engine>, report: Option<InAppReport>) {
    let go_next = engine.0.lock().is_ok_and(|mut inner| {
        let was_ended = inner.report.as_ref().is_some_and(|before| before.ended);
        let gone = report.is_none();
        let ended = report.as_ref().is_some_and(|now| now.ended);
        inner.report = report.map(|report| InAppReport { stamp_ms: wall_ms(), ..report });
        gone || (ended && !was_ended)
    });
    if let Ok(waker) = app.state::<Waker>().0.lock() {
        let _ = waker.send(Wake::Companion);
    }
    if go_next {
        std::thread::spawn(move || {
            go_on(&app);
        });
    }
}
