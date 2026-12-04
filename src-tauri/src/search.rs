//! Search and Continue Playing, for the player page: songs from Apple's public
//! catalogue, the app's own list of what was listened to, and opening a song
//! in the app the user listens on. The names and shapes must match
//! `src/lib/events.ts`.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use app_core::{
    catalog::{itunes::Itunes, FoundSong},
    history::{self, cover_name, stray_covers, History, Played},
    media::{source_app_from_id, SourceApp},
    open::link_for,
    picture::{data_url, thumbnail},
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::{now_ms, overlays, tray, MediaState, SettingsState};

const HISTORY_EVENT: &str = "player:history";
/// How many pixels a kept cover is on its longer side.
const COVER_SIZE: u32 = 320;

pub struct Search {
    history: Mutex<History>,
    /// Where the history is kept; `None` when the system gives no place for it.
    file: Option<PathBuf>,
    /// Where the songs' covers are kept, beside it.
    covers: Option<PathBuf>,
    /// The songs last found, so a pick names one of them by its place and the
    /// page never hands a link back.
    found: Mutex<Vec<FoundSong>>,
    /// Made at the first search, so an app that never searches holds nothing.
    catalog: OnceLock<Itunes>,
}

impl Search {
    /// Reads the history kept beside the settings.
    pub fn load(app: &AppHandle) -> Search {
        let file = app.path().app_config_dir().ok().map(|dir| dir.join("history.json"));
        let covers = file.as_deref().and_then(Path::parent).map(|dir| dir.join("covers"));
        let history = file.as_deref().map(history::load).unwrap_or_default();
        Search { history: Mutex::new(history), file, covers, found: Mutex::default(), catalog: OnceLock::new() }
    }
}

#[derive(Clone, Serialize)]
pub struct SongRow {
    title: String,
    artist: String,
    album: String,
    /// A small picture on Apple's picture servers; empty when there is none.
    cover: String,
}

#[derive(Clone, Serialize)]
pub struct SearchAnswer {
    songs: Vec<SongRow>,
    /// True when the catalogue could not be asked (no internet, say).
    failed: bool,
}

#[derive(Clone, Serialize)]
pub struct PlayedRow {
    title: String,
    artist: String,
    /// The app it played in, by name.
    app: String,
    /// The cover the player showed while it played, as a picture for the page;
    /// `None` when there was none.
    cover: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct OpenAnswer {
    opened: bool,
    /// What to tell the user, in a few words.
    said: String,
}

fn played_rows(history: &History, covers: Option<&Path>) -> Vec<PlayedRow> {
    history
        .list()
        .iter()
        .map(|song| PlayedRow {
            title: song.title.clone(),
            artist: song.artist.clone(),
            app: tray::app_name(&source_app_from_id(&song.app)),
            cover: covers
                .and_then(|dir| std::fs::read(dir.join(cover_name(song))).ok())
                .filter(|bytes| !bytes.is_empty())
                .map(|bytes| data_url(&bytes)),
        })
        .collect()
}

/// Keeps a small copy of the cover of `song`, which just joined the list, and
/// lets go of the covers of songs that left it.
fn keep_cover(covers: &Path, song: &Played, artwork: Option<&[u8]>, history: &History) {
    if let Some(small) = artwork.and_then(|bytes| thumbnail(bytes, COVER_SIZE)) {
        let kept = std::fs::create_dir_all(covers).and_then(|()| std::fs::write(covers.join(cover_name(song)), small));
        if let Err(error) = kept {
            eprintln!("could not keep a cover: {error}");
        }
    }
    let files: Vec<String> = std::fs::read_dir(covers)
        .map(|entries| entries.flatten().filter_map(|entry| entry.file_name().into_string().ok()).collect())
        .unwrap_or_default();
    for stray in stray_covers(files.iter().map(String::as_str), history) {
        let _ = std::fs::remove_file(covers.join(stray));
    }
}

/// Tells the history what is playing, and keeps the file and the page in step
/// when a song joins it. Call after every change to the media state, off the
/// main thread.
pub fn sync(app: &AppHandle) {
    // Continue Playing is part of the player and the big screen: with both off,
    // nothing is noted.
    let on = app.state::<SettingsState>().0.lock().map(|s| s.player_on).unwrap_or(false)
        || crate::link::big_screen_anywhere();
    let seen = app.state::<MediaState>().0.lock().ok().and_then(|state| {
        let session = state.current().filter(|_| on)?;
        let track = session.track.as_ref()?;
        let played = Played {
            title: track.title.clone(),
            artist: track.artist.clone(),
            album: track.album.clone(),
            app: session.id.clone(),
        };
        Some((played, session.playing, track.artwork.clone()))
    });
    let search = app.state::<Search>();
    let rows = {
        let mut history = search.history.lock().unwrap_or_else(|e| e.into_inner());
        if !history.see(now_ms(app), seen.as_ref().map(|(song, playing, _)| (song, *playing))) {
            return;
        }
        if let Some(file) = &search.file {
            if let Err(error) = history::save(file, &history) {
                eprintln!("could not save the history: {error}");
            }
        }
        if let (Some(covers), Some((song, _, artwork))) = (&search.covers, &seen) {
            keep_cover(covers, song, artwork.as_deref(), &history);
        }
        played_rows(&history, search.covers.as_deref())
    };
    let _ = app.emit(HISTORY_EVENT, rows);
}

/// The user pressed Enter in the search field. Only what they typed is sent.
#[tauri::command(async)]
pub fn player_search(search: tauri::State<'_, Search>, text: String) -> SearchAnswer {
    let answer = search.catalog.get_or_init(Itunes::new).songs(&text);
    let failed = answer.is_err();
    let songs = answer.unwrap_or_else(|error| {
        eprintln!("could not search: {error}");
        Vec::new()
    });
    let rows = songs
        .iter()
        .map(|song| SongRow {
            title: song.title.clone(),
            artist: song.artist.clone(),
            album: song.album.clone(),
            cover: song.cover_url.clone(),
        })
        .collect();
    if let Ok(mut found) = search.found.lock() {
        *found = songs;
    }
    SearchAnswer { songs: rows, failed }
}

/// The user picked the search result at `index`: it is opened in the app they
/// are listening on.
#[tauri::command(async)]
pub fn player_open(app: AppHandle, search: tauri::State<'_, Search>, index: usize) -> OpenAnswer {
    let Some(song) = search.found.lock().ok().and_then(|found| found.get(index).cloned()) else {
        return OpenAnswer { opened: false, said: "That song is gone; search again.".into() };
    };
    let listening_on = app
        .state::<MediaState>()
        .0
        .lock()
        .ok()
        .and_then(|state| state.current().map(|session| session.app.clone()));
    let Some(listening_on) = listening_on else {
        return OpenAnswer { opened: false, said: "Nothing is playing.".into() };
    };
    open_in(&app, &listening_on, &song.title, &song.artist, Some(&song.page))
}

/// What was listened to, newest first; asked when the search opens.
#[tauri::command(async)]
pub fn player_history(search: tauri::State<'_, Search>) -> Vec<PlayedRow> {
    search.history.lock().map(|history| played_rows(&history, search.covers.as_deref())).unwrap_or_default()
}

/// The user picked the song at `index` of Continue Playing: it is opened in
/// the app it played in.
#[tauri::command(async)]
pub fn player_resume(app: AppHandle, search: tauri::State<'_, Search>, index: usize) -> OpenAnswer {
    let Some(song) = search.history.lock().ok().and_then(|history| history.list().get(index).cloned())
    else {
        return OpenAnswer { opened: false, said: "That song is gone.".into() };
    };
    open_in(&app, &source_app_from_id(&song.app), &song.title, &song.artist, None)
}

/// The search field opened or closed: while it is open the player's window
/// may take the keyboard.
#[tauri::command(async)]
pub fn player_typing(app: AppHandle, on: bool) {
    overlays::set_typing(&app, on);
}

fn open_in(
    app: &AppHandle,
    listening_on: &SourceApp,
    title: &str,
    artist: &str,
    page: Option<&str>,
) -> OpenAnswer {
    let listening_on = stand_in(listening_on);
    let name = tray::app_name(&listening_on);
    // A music site in the browser: its own search is opened in its tab.
    if let SourceApp::Browser(site_name) = &listening_on {
        if let Some(site) = app_core::companion::Site::from_name(site_name) {
            let words = format!("{artist} {title}");
            return if crate::companion::search_on(app, site, words.trim()) {
                OpenAnswer { opened: true, said: format!("Searching {name}. Pick the song there.") }
            } else {
                OpenAnswer { opened: false, said: format!("{name} could not be reached in the browser.") }
            };
        }
    }
    let Some(link) = link_for(&listening_on, title, artist, page) else {
        return OpenAnswer {
            opened: false,
            said: format!("A song cannot be opened in {name} yet. Spotify and Apple Music can."),
        };
    };
    match hand_over(&link) {
        Ok(()) => OpenAnswer { opened: true, said: format!("Opened in {name}. Press play there.") },
        Err(error) => {
            eprintln!("could not open the song: {error}");
            OpenAnswer { opened: false, said: format!("{name} could not be opened.") }
        }
    }
}

/// A debug build can pretend the song plays in another app (`APP_OPEN_AS` set
/// to `spotify` or `applemusic`), so opening can be tried with the stand-in player.
fn stand_in(listening_on: &SourceApp) -> SourceApp {
    #[cfg(debug_assertions)]
    match std::env::var("APP_OPEN_AS").as_deref() {
        Ok("spotify") => return SourceApp::Spotify,
        Ok("applemusic") => return SourceApp::AppleMusic,
        _ => {}
    }
    listening_on.clone()
}

/// Hands the link to the system. A debug build writes it to the file named in
/// `APP_OPEN_LOG` instead, so tests never take over a real player.
fn hand_over(link: &str) -> Result<(), String> {
    #[cfg(debug_assertions)]
    if let Some(log) = std::env::var_os("APP_OPEN_LOG") {
        use std::io::Write;
        if !app_core::open::may_open(link) {
            return Err("not a link this app opens".to_string());
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
            .map_err(|error| error.to_string())?;
        return writeln!(file, "{link}").map_err(|error| error.to_string());
    }
    app_core::open::open(link)
}
