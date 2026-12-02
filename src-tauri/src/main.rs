#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod feed;
mod overlays;
mod tray;

use std::sync::{mpsc, Mutex};

use app_core::{
    audio::windows::WindowsAudioTap,
    media::{windows::WindowsMediaSource, MediaEvent, MediaSource},
    settings::{self, Settings},
    state::State,
};
use tauri::{Manager, RunEvent, WindowEvent};

/// Settings held in managed state for the rest of the app.
pub struct SettingsState(pub Mutex<Settings>);

/// What is playing and which session is followed, shared with the tray.
pub struct MediaState(pub Mutex<State>);

fn main() {
    let app = tauri::Builder::default()
        // A second launch does nothing visible.
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .invoke_handler(tauri::generate_handler![feed::light_state])
        .setup(|app| {
            let path = app.path().app_config_dir()?.join("settings.json");
            let settings = settings::load(&path);
            app.manage(MediaState(Mutex::new(State::new(settings.followed_source.clone()))));
            app.manage(SettingsState(Mutex::new(settings)));
            app.manage(overlays::Overlays::default());
            app.manage(feed::Feed::new(Box::new(WindowsAudioTap::new())));
            tray::install(app)?;

            // One thread folds media events into the state, then brings the
            // lights, what they are fed and the tray in line with it.
            let (tx, rx) = mpsc::channel();
            WindowsMediaSource::new().subscribe(tx);
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                for MediaEvent::Changed(sessions) in rx {
                    let changed = {
                        let media = handle.state::<MediaState>();
                        let mut state = media.0.lock().expect("state lock poisoned");
                        let before = tray::session_labels(&state);
                        let followed_changed = state.update(sessions);
                        followed_changed || before != tray::session_labels(&state)
                    };
                    feed::sync(&handle);
                    // Every event re-checks the lights, so a display plugged in
                    // or removed is picked up without a timer of our own.
                    overlays::sync(&handle);
                    if changed {
                        tray::refresh(&handle);
                    }
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to build the app");

    app.run(|app, event| match event {
        // The app lives in the tray with zero windows; only an explicit exit
        // (code is Some) from the Quit item may end it.
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        RunEvent::WindowEvent { event: WindowEvent::ScaleFactorChanged { .. }, .. } => {
            overlays::sync(app)
        }
        _ => {}
    });
}
