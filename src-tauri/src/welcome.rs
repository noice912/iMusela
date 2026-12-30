//! The one screen shown the first time the app starts: what it does, where it
//! lives, starting with Windows, and the browser extension.

use std::path::PathBuf;

use serde::Serialize;
use tauri::{path::BaseDirectory, AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::ForThisSystem as _;
use crate::{tray, SettingsState};

const LABEL: &str = "welcome";

#[derive(Serialize)]
pub struct WelcomeState {
    start_with_windows: bool,
    has_extension: bool,
}

/// Shows the welcome once, the first time the app starts. It counts as seen
/// as soon as it opens, so it never comes back to nag.
pub fn open_if_first_run(app: &AppHandle) {
    let first = app.state::<SettingsState>().0.lock().map(|s| !s.welcomed).unwrap_or(false);
    if !first {
        return;
    }
    tray::change_settings(app, |s| s.welcomed = true);
    let built = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("welcome/index.html".into()))
        .title("Welcome to iMusela")
        // A Mac draws the text larger, and "Got it" has to be in sight.
        .inner_size(520.0, if cfg!(target_os = "macos") { 780.0 } else { 600.0 })
        .resizable(false)
        .center()
        // A test build that must leave the keyboard alone shows it without taking focus.
        .focused(!(cfg!(debug_assertions) && std::env::var_os("APP_NO_KEYBOARD").is_some()))
        .additional_browser_args(crate::BROWSER_ARGS)
        .for_this_system()
        .build();
    if let Err(error) = built {
        eprintln!("could not show the welcome: {error}");
    }
}

/// The program that starts with Windows: this one.
fn exe() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

pub fn starts_with_windows() -> bool {
    #[cfg(any(windows, target_os = "macos"))]
    if let Some(exe) = exe() {
        return app_core::startup::enabled(&exe);
    }
    false
}

/// Switches starting with Windows; gives back whether it is on now.
pub fn set_start_with_windows(on: bool) -> bool {
    #[cfg(any(windows, target_os = "macos"))]
    if let Some(exe) = exe() {
        if let Err(error) = app_core::startup::set(&exe, on) {
            eprintln!("could not change starting with Windows: {error}");
        }
    }
    let _ = on;
    starts_with_windows()
}

fn extension_folder(app: &AppHandle) -> Option<PathBuf> {
    app.path().resolve("extension", BaseDirectory::Resource).ok().filter(|path| path.join("manifest.json").is_file())
}

#[tauri::command(async)]
pub fn welcome_state(app: AppHandle) -> WelcomeState {
    WelcomeState { start_with_windows: starts_with_windows(), has_extension: extension_folder(&app).is_some() }
}

#[tauri::command(async)]
pub fn welcome_startup(app: AppHandle, on: bool) -> bool {
    let now = set_start_with_windows(on);
    tray::refresh(&app);
    now
}

/// Opens the folder holding the browser extension, to load it in Chrome or Edge.
#[tauri::command(async)]
pub fn welcome_extension(app: AppHandle) -> bool {
    let Some(folder) = extension_folder(&app) else {
        return false;
    };
    app_core::open::show_folder(&folder).is_ok()
}

#[tauri::command(async)]
pub fn welcome_close(app: AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.destroy();
    }
}

/// Brings the welcome up if it is open. False when it is not.
#[cfg(target_os = "macos")]
pub fn raise(app: &AppHandle) -> bool {
    app.get_webview_window(LABEL).is_some_and(|window| window.set_focus().is_ok())
}
