//! The big screen: the player, cover flow, clock and lyrics filling the second
//! monitor. Its window is kept in line by `overlays`; this is what its page asks.

use std::sync::Mutex;

use app_core::net::Web;
use app_core::video::Video;
use tauri::AppHandle;

use crate::{overlays, tray};

/// The collapse button: the big screen goes away. With a second monitor it is
/// switched off; over the only monitor, it just leaves that monitor.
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
        }
    });
}

/// The tray's switch: what it says, and whether it is ticked.
pub fn tray_item(settings: &app_core::settings::Settings, displays: usize) -> (&'static str, bool) {
    if displays > 1 {
        ("Big screen on the second monitor", settings.stage_on)
    } else {
        ("Big screen on this monitor", settings.stage_on && settings.stage_here)
    }
}

/// The tray's switch was clicked.
pub fn flip(app: &AppHandle) {
    let displays = overlays::connected_displays(app).len();
    tray::change_settings(app, |settings| {
        let (_, ticked) = tray_item(settings, displays);
        if displays > 1 {
            settings.stage_on = !ticked;
        } else if ticked {
            settings.stage_here = false;
        } else {
            settings.stage_on = true;
            settings.stage_here = true;
        }
    });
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
