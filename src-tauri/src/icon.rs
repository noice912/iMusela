//! The icon by the clock: the app's own icon when nothing plays; while a song
//! does, its cover with a ring that beats (or rests, in calm).

use std::sync::Mutex;

use app_core::{
    icon::{IconArt, ICON_SIZE},
    palette::Palette,
    power::{icon_mode, IconMode},
};
use tauri::{image::Image, tray::TrayIcon, AppHandle, Manager};

use crate::{feed, now_ms, power_facts, tray::TRAY_ID, MediaState, SettingsState};

/// What the icon shows right now. Never lock this on the main thread: setting
/// the icon waits for the main thread while the lock is held.
pub struct Icon(Mutex<Shown>);

struct Shown {
    mode: IconMode,
    art: Option<IconArt>,
    /// What the art was made from: the size of the cover and the colours.
    made_from: Option<(usize, Palette)>,
    tooltip: Option<String>,
    /// Drawings since the mode last changed; only for the debug log.
    drawings: u32,
}

impl Default for Icon {
    fn default() -> Self {
        Icon(Mutex::new(Shown {
            mode: IconMode::App,
            art: None,
            made_from: None,
            tooltip: None,
            drawings: 0,
        }))
    }
}

/// What the icon should be doing, from the state as it is now.
pub fn mode_now(app: &AppHandle) -> IconMode {
    let now = now_ms(app);
    let (active, playing) = app
        .state::<MediaState>()
        .0
        .lock()
        .map(|state| (state.is_active(now), state.followed().is_some_and(|s| s.playing)))
        .unwrap_or((false, false));
    let settings = app.state::<SettingsState>().0.lock().map(|s| s.clone()).unwrap_or_default();
    // The icon lives on the display that carries the taskbar.
    let primary = app.primary_monitor().ok().flatten().and_then(|monitor| crate::overlays::monitor_id(&monitor));
    icon_mode(&power_facts(app), &settings, active, playing, primary.as_deref())
}

/// Brings the icon and its tooltip in line with the state. Call after
/// `feed::sync` (the colours come from there), off the main thread.
pub fn sync(app: &AppHandle) {
    let mode = mode_now(app);
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let icon = app.state::<Icon>();
    let mut shown = icon.0.lock().unwrap_or_else(|e| e.into_inner());

    if mode == IconMode::App {
        if shown.mode != IconMode::App {
            log_change(&shown, mode);
            shown.mode = IconMode::App;
            shown.art = None;
            shown.made_from = None;
            shown.drawings = 0;
            let _ = tray.set_icon(app.default_window_icon().cloned());
            #[cfg(target_os = "macos")]
            app_core::mac::dock_icon(None);
        }
        set_tooltip(&tray, &mut shown, app, app.config().product_name.clone());
        return;
    }

    // The song that is playing, or the one that just paused.
    let now = now_ms(app);
    let session = app.state::<MediaState>().0.lock().ok().and_then(|s| s.listen_to(now).cloned());
    let track = session.as_ref().and_then(|session| session.track.as_ref());
    let playing = session.as_ref().is_some_and(|session| session.playing);
    let cover = track.and_then(|track| track.artwork.as_deref());
    let made_from = (cover.map_or(0, <[u8]>::len), feed::palette(app));
    let new_art = shown.art.is_none() || (session.is_some() && shown.made_from != Some(made_from));
    if new_art {
        shown.art = Some(IconArt::new(cover, made_from.1));
        shown.made_from = Some(made_from);
        // On a Mac the cover is the picture in the Dock too, without the ring:
        // the Dock is no place for something that moves all the time.
        #[cfg(target_os = "macos")]
        app_core::mac::dock_icon(cover.and_then(app_core::icon::dock_picture).as_deref());
    }
    if shown.mode != mode {
        log_change(&shown, mode);
        shown.mode = mode;
        shown.drawings = 0;
    } else if !new_art {
        // Nothing about the picture changed; the beat moves the ring by itself.
        set_tooltip(&tray, &mut shown, app, tooltip_for(track, playing, crate::safe_mode(app)));
        return;
    }
    // A new song or a new mode starts from the resting ring.
    draw(&tray, &mut shown, 0);
    set_tooltip(&tray, &mut shown, app, tooltip_for(track, playing, crate::safe_mode(app)).or(app.config().product_name.clone()));
}

/// The beat moved the ring. Called from the beat thread, at most 15 times a second.
pub fn beat(app: &AppHandle, step: u8) {
    let icon = app.state::<Icon>();
    let Ok(mut shown) = icon.0.lock() else {
        return;
    };
    if shown.mode != IconMode::Beating {
        return;
    }
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        draw(&tray, &mut shown, step);
    }
}

fn draw(tray: &TrayIcon, shown: &mut Shown, step: u8) {
    if let Some(art) = &shown.art {
        let _ = tray.set_icon(Some(Image::new_owned(art.frame(step), ICON_SIZE, ICON_SIZE)));
        shown.drawings += 1;
    }
}

fn set_tooltip(tray: &TrayIcon, shown: &mut Shown, app: &AppHandle, text: Option<String>) {
    // While the sleep timer is set, a line under the rest says so. Windows
    // keeps only so much: the song's name gives way to the lines under it.
    let text = text.map(|text| app_core::icon::fit_tooltip(&text, crate::sleep::choice(app).tooltip_line()));
    if text.is_some() && shown.tooltip != text {
        let _ = tray.set_tooltip(text.as_deref());
        shown.tooltip = text;
    }
}

/// "Title - Artist" (with "Paused" under it while it waits), or nothing when
/// the player gave no title. In safe mode, with swearing masked.
fn tooltip_for(track: Option<&app_core::media::Track>, playing: bool, safe: bool) -> Option<String> {
    let track = track?;
    app_core::icon::tooltip(&track.title, &track.artist, playing, |name| crate::player::shown_name(name, safe))
}

fn log_change(shown: &Shown, to: IconMode) {
    if cfg!(debug_assertions) {
        eprintln!("icon: {:?} -> {to:?} after {} drawings", shown.mode, shown.drawings);
    }
}
