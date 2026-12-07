//! The in-app player: a window of the app's own, never shown, in which
//! YouTube's embedded player plays a song's video with its sound (see
//! `app_core::inapp` and the page in src/engine). It is built the first time
//! a song is played in iMusela and stays, empty, until the app closes.

use std::sync::Mutex;

use app_core::inapp::{self, InAppReport};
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

/// Plays the song in iMusela. Looks for its videos first, so not for the
/// main thread. An error says, in a few words, why it cannot play.
pub fn play(app: &AppHandle, title: &str, artist: &str, album: &str) -> Result<(), String> {
    let ids = song_videos(&Web::new(), title, artist, MOST_VIDEOS).map_err(|error| {
        eprintln!("could not find the song's videos: {error}");
        "YouTube could not be reached.".to_string()
    })?;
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
