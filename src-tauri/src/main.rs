#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod tray;

use std::sync::Mutex;

use app_core::settings::{self, Settings};
use tauri::{Manager, RunEvent};

/// Settings held in managed state for the rest of the app.
pub struct SettingsState(pub Mutex<Settings>);

fn main() {
    let app = tauri::Builder::default()
        // A second launch does nothing visible.
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .setup(|app| {
            let path = app.path().app_config_dir()?.join("settings.json");
            app.manage(SettingsState(Mutex::new(settings::load(&path))));
            tray::install(app)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to build the app");

    app.run(|_app, event| {
        // The app lives in the tray with zero windows; only an explicit exit
        // (code is Some) from the Quit item may end it.
        if let RunEvent::ExitRequested { code: None, api, .. } = event {
            api.prevent_exit();
        }
    });
}
