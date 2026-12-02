//! Opens, moves and closes the light windows so they match what
//! `app_core::displays::reconcile` says should exist.

use std::sync::Mutex;

use app_core::displays::{reconcile, Display, WindowAction};
use app_core::power::showing;
use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::{now_ms, power_facts, MediaState, SettingsState};

#[cfg(windows)]
mod windows;

const LIGHT_PAGE: &str = "light/index.html";
const LIGHT_LABEL_PREFIX: &str = "light-";

/// The displays that have a light right now, each as it was when its light was
/// opened or last moved.
#[derive(Default)]
pub struct Overlays(Mutex<Vec<Display>>);

/// Every connected display, in the system's order.
pub fn connected_displays(app: &AppHandle) -> Vec<Display> {
    let monitors = app.available_monitors().unwrap_or_default();
    monitors
        .iter()
        .enumerate()
        .map(|(index, monitor)| Display {
            id: monitor.name().cloned().unwrap_or_else(|| format!("display-{index}")),
            x: monitor.position().x,
            y: monitor.position().y,
            width: monitor.size().width,
            height: monitor.size().height,
            scale: monitor.scale_factor(),
        })
        .collect()
}

/// Brings the light windows in line with the displays, the settings, whether
/// music is playing (or stopped less than ten seconds ago) and whether
/// something full screen is in front. Safe to call from any thread, as often as needed.
pub fn sync(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || sync_now(&handle));
}

fn sync_now(app: &AppHandle) {
    let active = app
        .state::<MediaState>()
        .0
        .lock()
        .map(|state| state.is_active(now_ms(app)))
        .unwrap_or(false);
    let Ok(settings) = app.state::<SettingsState>().0.lock().map(|s| s.clone()) else {
        return;
    };
    let overlays = app.state::<Overlays>();
    // Opening a window can raise events that ask for another sync; that one can wait.
    let Ok(mut open) = overlays.0.try_lock() else {
        return;
    };

    // A display with something full screen in front gets no light, as if it
    // were not there.
    let displays = showing(&connected_displays(app), &power_facts(app), &settings);
    for action in reconcile(&displays, &open, &settings, active) {
        match action {
            WindowAction::Open(display) => match open_light(app, &display) {
                Ok(()) => open.push(display),
                Err(error) => eprintln!("could not open the light on {}: {error}", display.id),
            },
            WindowAction::Move(display) => {
                if let Some(window) = app.get_webview_window(&label_for(&display.id)) {
                    if let Err(error) = place(&window, &display) {
                        eprintln!("could not move the light on {}: {error}", display.id);
                    }
                }
                if let Some(current) = open.iter_mut().find(|d| d.id == display.id) {
                    *current = display;
                }
            }
            WindowAction::Close(id) => {
                if let Some(window) = app.get_webview_window(&label_for(&id)) {
                    let _ = window.destroy();
                }
                open.retain(|d| d.id != id);
            }
        }
    }
}

/// Window labels allow few characters, so the display id is reduced to letters and digits.
fn label_for(display_id: &str) -> String {
    let safe: String = display_id.chars().filter(char::is_ascii_alphanumeric).collect();
    format!("{LIGHT_LABEL_PREFIX}{safe}")
}

/// A see-through, click-through, always-on-top window covering one display.
fn open_light(app: &AppHandle, display: &Display) -> tauri::Result<()> {
    let window =
        WebviewWindowBuilder::new(app, label_for(&display.id), WebviewUrl::App(LIGHT_PAGE.into()))
            .transparent(true)
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .shadow(false)
            .focused(false)
            .resizable(false)
            .visible(false)
            .build()?;
    place(&window, display)?;
    window.set_ignore_cursor_events(true)?;
    show(&window)
}

fn place(window: &WebviewWindow, display: &Display) -> tauri::Result<()> {
    window.set_position(PhysicalPosition::new(display.x, display.y))?;
    // One pixel short of the display, so Windows does not treat it as a full-screen app.
    window.set_size(PhysicalSize::new(display.width, display.height.saturating_sub(1)))
}

#[cfg(windows)]
fn show(window: &WebviewWindow) -> tauri::Result<()> {
    windows::show_passive(window)
}

#[cfg(not(windows))]
fn show(window: &WebviewWindow) -> tauri::Result<()> {
    window.show()
}
