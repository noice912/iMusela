//! The moving wallpaper: makes the soft cover once per song and tells the
//! wallpaper pages what to show. The event name and shape must match
//! `src/lib/events.ts`.

use std::sync::Mutex;

use app_core::{media::Session, power::is_calm, wallpaper::soft_cover};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::{power_facts, MediaState, SettingsState};

const STATE_EVENT: &str = "wallpaper:state";

#[derive(Default)]
pub struct Wallpaper {
    now: Mutex<Now>,
}

#[derive(Default)]
struct Now {
    /// The song the soft cover was made for.
    song: Option<String>,
    cover: Option<String>,
    told: Option<WallpaperState>,
}

/// Everything a wallpaper page shows.
#[derive(Clone, Default, PartialEq, Serialize)]
pub struct WallpaperState {
    cover: Option<String>,
    /// Moving and shown while the song plays; faded out while it is paused.
    playing: bool,
    /// On battery or in Energy Saver: the picture stays still.
    calm: bool,
    /// A debug build can paint one flat test colour instead, to check where
    /// the window shows (`APP_WALLPAPER_TEST`).
    test: bool,
}

fn song_of(session: &Session) -> Option<String> {
    let track = session.track.as_ref()?;
    let cover = track.artwork.as_ref().map_or(0, Vec::len);
    Some(format!("{}\u{0}{}\u{0}{}\u{0}{cover}", session.id, track.title, track.artist))
}

fn test_colour() -> bool {
    cfg!(debug_assertions) && std::env::var_os("APP_WALLPAPER_TEST").is_some()
}

/// Brings the soft cover and what the pages were told in line with the song.
/// Runs on the follow thread; decides under the lock, tells after it.
pub fn sync(app: &AppHandle) {
    let settings = app.state::<SettingsState>().0.lock().map(|s| s.clone()).unwrap_or_default();
    let session = app.state::<MediaState>().0.lock().ok().and_then(|state| state.current().cloned());
    let wallpaper = app.state::<Wallpaper>();
    let tell = {
        let mut now = wallpaper.now.lock().unwrap_or_else(|e| e.into_inner());
        let song = session.as_ref().filter(|_| settings.wallpaper_on).and_then(song_of);
        if now.song != song {
            // Made once per song; switched off, nothing is kept.
            now.cover = session
                .as_ref()
                .filter(|_| song.is_some())
                .and_then(|s| s.track.as_ref())
                .and_then(|track| track.artwork.as_deref())
                .and_then(soft_cover);
            now.song = song;
        }
        let state = WallpaperState {
            cover: now.cover.clone(),
            playing: session.as_ref().is_some_and(|s| s.playing),
            calm: is_calm(&power_facts(app), &settings),
            test: test_colour(),
        };
        if now.told.as_ref() == Some(&state) {
            None
        } else {
            now.told = Some(state.clone());
            Some(state)
        }
    };
    if let Some(state) = tell {
        let _ = app.emit(STATE_EVENT, state);
    }
}

/// Whether there is a picture to make a wallpaper from.
pub fn has_cover(app: &AppHandle) -> bool {
    test_colour()
        || app.state::<Wallpaper>().now.lock().map(|now| now.cover.is_some()).unwrap_or(false)
}

/// Asked by a wallpaper page once, as it opens.
#[tauri::command(async)]
pub fn wallpaper_state(wallpaper: tauri::State<'_, Wallpaper>) -> WallpaperState {
    wallpaper.now.lock().ok().and_then(|now| now.told.clone()).unwrap_or_default()
}
