//! The window calls only a Mac needs. All of them on the main thread, where
//! the overlays are opened and moved.

use app_core::displays::Display;
use app_core::mac::{show_window, window_hover, window_typing, Place};
use tauri::window::{Effect, EffectState, EffectsBuilder};
use tauri::{Emitter, LogicalPosition, LogicalSize, Manager, WebviewWindow};

/// The player's corners, as its page draws them.
const CORNER: f64 = 12.0;

/// Shows the window in its place among the others. iMusela does not come to
/// the front for it.
pub fn show(window: &WebviewWindow, place: Place) -> tauri::Result<()> {
    let handle = window.ns_window()?;
    unsafe { show_window(handle, place) };
    Ok(())
}

/// Puts the window over `area`. Each display has a scale of its own, and a
/// window still on another one would be measured by that one's: so the place
/// is given in points, which are the same everywhere.
pub fn put(window: &WebviewWindow, area: &Display, height: u32) -> tauri::Result<()> {
    let points = |pixels: f64| pixels / area.scale.max(0.1);
    // The size first: a window without a title bar grows from its lower edge,
    // so its top would no longer be where it was put.
    window.set_size(LogicalSize::new(points(area.width.into()), points(height.into())))?;
    window.set_position(LogicalPosition::new(points(area.x.into()), points(area.y.into())))
}

/// The system's own blur behind the window. True when it is glass now.
pub fn glass(window: &WebviewWindow, on: bool) -> bool {
    let wanted =
        on.then(|| EffectsBuilder::new().effect(Effect::HudWindow).state(EffectState::Active).radius(CORNER).build());
    window.set_effects(wanted).is_ok() && on
}

/// Tells the window's page when the mouse is over it (`hover`), which it
/// does not notice itself while another app is in front.
pub fn hover(window: &WebviewWindow) {
    let app = window.app_handle().clone();
    if let Ok(handle) = window.ns_window() {
        let tell = move |label: &str, inside: bool| {
            let _ = app.emit_to(label, "hover", inside);
        };
        unsafe { window_hover(handle, window.label(), tell) };
    }
}

pub fn typing(window: &WebviewWindow, on: bool) {
    if let Ok(handle) = window.ns_window() {
        unsafe { window_typing(handle, on) };
    }
}
