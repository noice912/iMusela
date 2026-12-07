//! The in-app player: a window of the app's own, never shown, in which
//! YouTube's embedded player plays a song's video with its sound (see
//! `app_core::inapp` and the page in src/engine). It is built the first time
//! a song is played in iMusela and stays, empty, until the app closes.

use std::sync::Mutex;

use app_core::inapp::{self, InAppReport};
use app_core::pool::PoolError;
use app_core::media::{Command, Session};
use app_core::net::Web;
use app_core::video::song_videos;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::{lyrics::wall_ms, Wake, Waker};

const LABEL: &str = "engine";
/// How many of a song's videos are tried before it is given up.
const MOST_VIDEOS: usize = 5;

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
fn pool_videos(app: &AppHandle, spotify_id: Option<&str>, title: &str, artist: &str) -> Vec<String> {
    let (Some(id), Some(pool)) = (spotify_id, crate::pool::client(app)) else {
        return Vec::new();
    };
    match pool.videos(id, title, artist, None) {
        Ok(ids) => ids,
        Err(PoolError::SignedOut) => {
            crate::pool::signed_out(app);
            Vec::new()
        }
        Err(PoolError::Failed(error)) => {
            eprintln!("could not ask the pool for the song's video: {error}");
            Vec::new()
        }
    }
}

/// Plays the song in iMusela: the pool's videos for it when signed in to the
/// pool (`spotify_id` is the song's id there), else the first found on
/// YouTube. Looks for them first, so not for the main thread. An error says,
/// in a few words, why it cannot play.
pub fn play(app: &AppHandle, title: &str, artist: &str, album: &str, spotify_id: Option<&str>) -> Result<(), String> {
    let from_pool = pool_videos(app, spotify_id, title, artist);
    let ids = if from_pool.is_empty() {
        song_videos(&Web::new(), title, artist, MOST_VIDEOS).map_err(|error| {
            eprintln!("could not find the song's videos: {error}");
            "YouTube could not be reached.".to_string()
        })?
    } else {
        from_pool.clone()
    };
    if ids.is_empty() {
        return Err("No video of that song was found.".into());
    }
    let song = EngineSong {
        ids,
        title: title.to_string(),
        artist: artist.to_string(),
        album: album.to_string(),
        duration_ms: None,
        muted: cfg!(debug_assertions),
    };
    let ready = {
        let engine = app.state::<Engine>();
        let mut inner = engine.0.lock().map_err(|_| "The player is not ready.".to_string())?;
        inner.from_pool = spotify_id.filter(|_| !from_pool.is_empty()).map(|id| (id.to_string(), from_pool));
        if !inner.ready {
            inner.waiting = Some(song.clone());
        }
        inner.ready
    };
    if ready {
        app.emit_to(LABEL, "engine:play", song).map_err(|error| {
            eprintln!("could not tell the player: {error}");
            "The player is not ready.".to_string()
        })?;
    } else if app.get_webview_window(LABEL).is_none() {
        build(app)?;
    }
    Ok(())
}

fn build(app: &AppHandle) -> Result<(), String> {
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("engine/index.html".into()))
        .title("iMusela")
        .inner_size(320.0, 180.0)
        .visible(false)
        .focused(false)
        .skip_taskbar(true)
        .additional_browser_args(crate::BROWSER_ARGS)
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

/// Passes a button of the player on to the page.
pub fn command(app: &AppHandle, command: Command) {
    let (name, position_ms) = match command {
        Command::Play => ("play", None),
        Command::Pause => ("pause", None),
        Command::Toggle => ("toggle", None),
        Command::Next => ("next", None),
        Command::Previous => ("previous", None),
        Command::Seek(at) => ("seek", Some(at)),
    };
    let said = EngineCommand { name: name.to_string(), position_ms };
    if let Err(error) = app.emit_to(LABEL, "engine:command", said) {
        eprintln!("could not press {name}: {error}");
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

/// The page says where its song is; nothing when none of its videos would play.
#[tauri::command]
pub fn engine_report(app: AppHandle, engine: tauri::State<'_, Engine>, report: Option<InAppReport>) {
    if let Ok(mut inner) = engine.0.lock() {
        inner.report = report.map(|report| InAppReport { stamp_ms: wall_ms(), ..report });
    }
    if let Ok(waker) = app.state::<Waker>().0.lock() {
        let _ = waker.send(Wake::Companion);
    }
}
