//! Opens, moves and closes the light windows and the lyrics window so they
//! match what `app_core::displays` says should exist.

use std::sync::Mutex;

use app_core::displays::{
    lyrics_display, lyrics_region, reconcile, reconcile_wanted, Display, WindowAction,
};
use app_core::power::showing;
use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::{lyrics, now_ms, power_facts, MediaState, SettingsState};

#[cfg(windows)]
mod windows;

/// One sort of window that sits over the desktop.
struct Kind {
    name: &'static str,
    page: &'static str,
    label_prefix: &'static str,
    /// Stop one pixel short of the bottom. A window that covers a whole
    /// display would otherwise be treated by Windows as a full-screen app.
    one_short: bool,
}

const LIGHT: Kind =
    Kind { name: "light", page: "light/index.html", label_prefix: "light-", one_short: true };
const LYRICS: Kind =
    Kind { name: "lyrics", page: "lyrics/index.html", label_prefix: "lyrics-", one_short: false };

/// The windows that are open right now.
#[derive(Default)]
pub struct Overlays(Mutex<Open>);

#[derive(Default)]
struct Open {
    /// The displays that have a light, each as it was when its light was
    /// opened or last moved.
    lights: Vec<Display>,
    /// The part of a display the lyrics window covers; one at most.
    lyrics: Vec<Display>,
}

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

/// Brings the light windows and the lyrics window in line with the displays,
/// the settings, whether music is playing (or stopped less than ten seconds
/// ago), whether there are lyrics and whether something full screen is in
/// front. Safe to call from any thread, as often as needed.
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

    // A display with something full screen in front gets no light and no
    // lyrics, as if it were not there.
    let connected = connected_displays(app);
    let displays = showing(&connected, &power_facts(app), &settings);
    let lights = reconcile(&displays, &open.lights, &settings, active);
    apply(app, &LIGHT, lights, &mut open.lights);

    let (has_lines, waiting) = lyrics::status(app);
    // An open window stays through the short wait for the next song's lyrics,
    // so it is not closed and opened again at every change of song.
    let has_lyrics = has_lines || (waiting && !open.lyrics.is_empty());
    let main = app.primary_monitor().ok().flatten().and_then(|monitor| monitor.name().cloned());
    let wanted: Vec<Display> =
        lyrics_display(&connected, &settings, main.as_deref(), has_lyrics, active)
            .filter(|chosen| displays.iter().any(|display| display.id == chosen.id))
            .map(|chosen| lyrics_region(&free_part(app, chosen)))
            .into_iter()
            .collect();
    let lyrics = reconcile_wanted(&wanted, &open.lyrics);
    apply(app, &LYRICS, lyrics, &mut open.lyrics);
}

/// Opens, moves and closes windows of one kind, and keeps `open` in step.
fn apply(app: &AppHandle, kind: &Kind, actions: Vec<WindowAction>, open: &mut Vec<Display>) {
    for action in actions {
        match action {
            WindowAction::Open(display) => match open_window(app, kind, &display) {
                Ok(()) => open.push(display),
                Err(error) => {
                    eprintln!("could not open the {} on {}: {error}", kind.name, display.id)
                }
            },
            WindowAction::Move(display) => {
                if let Some(window) = app.get_webview_window(&label_for(kind, &display.id)) {
                    if let Err(error) = place(&window, kind, &display) {
                        eprintln!("could not move the {} on {}: {error}", kind.name, display.id);
                    }
                }
                if let Some(current) = open.iter_mut().find(|d| d.id == display.id) {
                    *current = display;
                }
            }
            WindowAction::Close(id) => {
                if let Some(window) = app.get_webview_window(&label_for(kind, &id)) {
                    let _ = window.destroy();
                }
                open.retain(|d| d.id != id);
            }
        }
    }
}

/// The part of `display` that the taskbar leaves free; the whole of it when
/// the system does not say.
fn free_part(app: &AppHandle, display: Display) -> Display {
    let monitors = app.available_monitors().unwrap_or_default();
    match monitors.iter().find(|monitor| monitor.name() == Some(&display.id)) {
        Some(monitor) => {
            let free = monitor.work_area();
            Display {
                x: free.position.x,
                y: free.position.y,
                width: free.size.width,
                height: free.size.height,
                ..display
            }
        }
        None => display,
    }
}

/// Window labels allow few characters, so the display id is reduced to letters and digits.
fn label_for(kind: &Kind, display_id: &str) -> String {
    let safe: String = display_id.chars().filter(char::is_ascii_alphanumeric).collect();
    format!("{}{safe}", kind.label_prefix)
}

/// A see-through, click-through, always-on-top window over `area`.
fn open_window(app: &AppHandle, kind: &Kind, area: &Display) -> tauri::Result<()> {
    let window =
        WebviewWindowBuilder::new(app, label_for(kind, &area.id), WebviewUrl::App(kind.page.into()))
            .transparent(true)
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .shadow(false)
            .focused(false)
            .resizable(false)
            .visible(false)
            .build()?;
    place(&window, kind, area)?;
    window.set_ignore_cursor_events(true)?;
    show(&window)
}

fn place(window: &WebviewWindow, kind: &Kind, area: &Display) -> tauri::Result<()> {
    window.set_position(PhysicalPosition::new(area.x, area.y))?;
    let height = if kind.one_short { area.height.saturating_sub(1) } else { area.height };
    window.set_size(PhysicalSize::new(area.width, height))
}

#[cfg(windows)]
fn show(window: &WebviewWindow) -> tauri::Result<()> {
    windows::show_passive(window)
}

#[cfg(not(windows))]
fn show(window: &WebviewWindow) -> tauri::Result<()> {
    window.show()
}
