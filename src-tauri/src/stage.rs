//! The big screen: the player, cover flow, clock and lyrics filling the second
//! monitor, or in a window of its own over the only one. Its window is kept
//! in line by `overlays`; this is what its page asks.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use app_core::net::Web;
use app_core::settings::{Settings, WindowPlace};
use app_core::video::Video;
use tauri::{AppHandle, Manager, WebviewWindow};

use crate::{overlays, tray, SettingsState};

/// The collapse button, or the window's own close button: the big screen goes
/// away. With a second monitor it is switched off; over the only monitor it
/// leaves it, in a window or filling it.
#[tauri::command(async)]
pub fn stage_close(app: AppHandle) {
    // On a TV, it leaves the TV too; the TV stays connected until it is
    // disconnected in Windows' Cast list.
    crate::cast::stop(&app);
    let several = overlays::connected_displays(&app).len() > 1;
    tray::change_settings(&app, |settings| {
        if several {
            settings.stage_on = false;
        } else {
            settings.stage_here = false;
            settings.stage_window = false;
        }
    });
}

/// The tray's switch for the big screen on a second monitor, or filling the only one.
pub const FILL_ID: &str = "stage";
/// The tray's switch for the big screen in a window, over the only monitor.
pub const WINDOW_ID: &str = "stage-window";

/// The tray's switches: their ids, what they say and whether each is ticked.
/// With one monitor there are two: in a window, and filling the monitor.
pub fn tray_items(settings: &Settings, displays: usize) -> Vec<(&'static str, &'static str, bool)> {
    if displays > 1 {
        return vec![(FILL_ID, "Big screen on the second monitor", settings.stage_on)];
    }
    vec![
        (WINDOW_ID, "Big screen in a window", settings.stage_on && settings.stage_window && !settings.stage_here),
        (FILL_ID, "Big screen filling this monitor", settings.stage_on && settings.stage_here),
    ]
}

/// Whether the big screen is switched on to show, in any form.
pub fn switched_on(settings: &Settings, displays: usize) -> bool {
    tray_items(settings, displays).iter().any(|(_, _, ticked)| *ticked)
}

/// One of the tray's switches (`id`) was clicked.
pub fn flip(app: &AppHandle, id: &str) {
    let displays = overlays::connected_displays(app).len();
    tray::change_settings(app, |settings| {
        let ticked = tray_items(settings, displays).iter().any(|(item, _, ticked)| *item == id && *ticked);
        if displays > 1 {
            settings.stage_on = !ticked;
        } else if ticked {
            // Off, not the other form.
            settings.stage_here = false;
            settings.stage_window = false;
        } else {
            settings.stage_on = true;
            settings.stage_here = id == FILL_ID;
            settings.stage_window = id == WINDOW_ID;
        }
    });
}

/// Shows the big screen for the user, who asked for it: switched on if it is
/// off (in a window over the only monitor), and its window brought up.
pub fn bring_up(app: &AppHandle) {
    let displays = overlays::connected_displays(app).len();
    let on = app.state::<SettingsState>().0.lock().map(|settings| switched_on(&settings, displays)).unwrap_or(false);
    if !on {
        flip(app, if displays > 1 { FILL_ID } else { WINDOW_ID });
    }
    overlays::raise_stage_window(app);
}

/// How long the window is left still before where it is is kept.
const SETTLE: Duration = Duration::from_millis(600);
static MOVES: AtomicU64 = AtomicU64::new(0);

/// The big screen's window was moved or resized: once it is left still, where
/// it is is kept for the next time it opens. Not while minimised or maximised.
pub fn window_moved(app: &AppHandle, window: &WebviewWindow) {
    if window.is_minimized().unwrap_or(true) || window.is_maximized().unwrap_or(true) {
        return;
    }
    let (Ok(at), Ok(size)) = (window.outer_position(), window.outer_size()) else {
        return;
    };
    let place = WindowPlace { x: at.x, y: at.y, width: size.width, height: size.height };
    let turn = MOVES.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(SETTLE);
        if MOVES.load(Ordering::SeqCst) == turn {
            keep_place(&app, place);
        }
    });
}

/// Saves the window's place, and nothing else: no window needs to change for it.
fn keep_place(app: &AppHandle, place: WindowPlace) {
    let snapshot = app.state::<SettingsState>().0.lock().ok().and_then(|mut settings| {
        (settings.stage_window_place != Some(place)).then(|| {
            settings.stage_window_place = Some(place);
            settings.clone()
        })
    });
    if let (Some(snapshot), Ok(dir)) = (snapshot, app.path().app_config_dir()) {
        if let Err(error) = app_core::settings::save(&dir.join("settings.json"), &snapshot) {
            eprintln!("could not keep where the big screen's window is: {error}");
        }
    }
}

/// The last song asked about and its videos, so a page that opens again does
/// not search again.
static VIDEOS: Mutex<Option<(String, Vec<Video>)>> = Mutex::new(None);

/// The music videos for a song, best first, for the big screen's background:
/// asked by its page once per song. Only the title and artist are sent, and
/// then each video's id for its thumbnail.
/// None at all in safe mode: a video can show what lyrics masking cannot hide.
#[tauri::command(async)]
pub fn stage_video(app: AppHandle, title: String, artist: String) -> Vec<Video> {
    if crate::safe_mode(&app) {
        return Vec::new();
    }
    let key = format!("{}
{}", title.to_lowercase(), artist.to_lowercase());
    if let Some((known, ids)) = VIDEOS.lock().ok().and_then(|held| held.clone()) {
        if known == key {
            return ids;
        }
    }
    // Kept on disk for a month; "none found" only for a few days. ("videos":
    // those kept as "video" were found before their colours were read.)
    let kept = crate::cache::get::<Vec<Video>>("videos", &key, 30 * crate::cache::DAY)
        .filter(|ids| !ids.is_empty())
        .or_else(|| crate::cache::get("videos", &key, 3 * crate::cache::DAY));
    let ids = kept.unwrap_or_else(|| match app_core::video::find(&Web::new(), &title, &artist) {
        Ok(ids) => {
            crate::cache::put("videos", &key, &ids);
            ids
        }
        Err(error) => {
            eprintln!("could not look for the video: {error}");
            Vec::new()
        }
    });
    #[cfg(debug_assertions)]
    eprintln!("video: {ids:?} for \"{title}\"");
    if let Ok(mut held) = VIDEOS.lock() {
        *held = Some((key, ids.clone()));
    }
    ids
}

/// The colours of video `id` as it plays (see `app_core::storyboard`), for
/// the big screen's clock and accents: asked by its page when a video starts.
/// Only the video's id is sent. Kept on disk for a month; `None` when the
/// video has none to give.
#[tauri::command(async)]
pub fn stage_video_timeline(id: String) -> Option<app_core::storyboard::Timeline> {
    if !app_core::storyboard::is_video_id(&id) {
        return None;
    }
    if let Some(kept) = crate::cache::get("timeline", &id, 30 * crate::cache::DAY) {
        return Some(kept);
    }
    match app_core::storyboard::timeline(&Web::new(), &id) {
        Ok(timeline) => {
            crate::cache::put("timeline", &id, &timeline);
            Some(timeline)
        }
        Err(error) => {
            eprintln!("could not read the video's colours: {error}");
            None
        }
    }
}
