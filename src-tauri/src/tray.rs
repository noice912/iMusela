use app_core::{
    media::{Session, SourceApp},
    settings,
    state::State,
};
use tauri::{
    menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::TrayIconBuilder,
    App, AppHandle, Manager,
};

use crate::{MediaState, SettingsState};

const TRAY_ID: &str = "main";
const QUIT_ID: &str = "quit";
const AUTOMATIC_ID: &str = "auto";
const SOURCE_PREFIX: &str = "src:";

/// Adds the tray icon with the source chooser and Quit. The tooltip is the product name from config.
/// Needs `MediaState` to be managed already.
pub fn install(app: &App) -> tauri::Result<()> {
    let menu = build_menu(app.handle())?;

    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            if id == QUIT_ID {
                app.exit(0);
            } else if id == AUTOMATIC_ID {
                choose(app, None);
            } else if let Some(source) = id.strip_prefix(SOURCE_PREFIX) {
                choose(app, Some(source.to_string()));
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    if let Some(name) = &app.config().product_name {
        tray = tray.tooltip(name);
    }
    tray.build(app)?;
    Ok(())
}

/// Rebuilds the tray menu from the current state. Safe to call from any thread.
pub fn refresh(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(tray) = handle.tray_by_id(TRAY_ID) else {
            return;
        };
        if let Ok(menu) = build_menu(&handle) {
            let _ = tray.set_menu(Some(menu));
        }
    });
}

/// What the menu shows for each session; a change here means the menu must be rebuilt.
pub fn session_labels(state: &State) -> Vec<(String, String)> {
    state
        .sessions()
        .iter()
        .map(|s| (s.id.clone(), session_label(s)))
        .collect()
}

/// The user picked a source (`None` is Automatic): remember it, save it, refresh.
fn choose(app: &AppHandle, choice: Option<String>) {
    if let Ok(mut state) = app.state::<MediaState>().0.lock() {
        state.set_user_choice(choice.clone());
    }
    let snapshot = {
        let settings_state = app.state::<SettingsState>();
        let Ok(mut current) = settings_state.0.lock() else {
            return;
        };
        current.followed_source = choice;
        current.clone()
    };
    if let Ok(dir) = app.path().app_config_dir() {
        if let Err(err) = settings::save(&dir.join("settings.json"), &snapshot) {
            eprintln!("could not save settings: {err}");
        }
    }
    refresh(app);
}

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let media = app.state::<MediaState>();
    let state = media.0.lock().expect("state lock poisoned");

    let following = MenuItem::new(app, following_text(&state), false, None::<&str>)?;
    let automatic = CheckMenuItem::with_id(
        app,
        AUTOMATIC_ID,
        "Automatic",
        true,
        state.user_choice().is_none(),
        None::<&str>,
    )?;
    let mut sources = Vec::new();
    for session in state.sessions() {
        sources.push(CheckMenuItem::with_id(
            app,
            format!("{SOURCE_PREFIX}{}", session.id),
            session_label(session),
            true,
            state.user_choice() == Some(session.id.as_str()),
            None::<&str>,
        )?);
    }
    drop(state);

    let mut items: Vec<&dyn IsMenuItem<tauri::Wry>> = vec![&automatic];
    items.extend(sources.iter().map(|s| s as &dyn IsMenuItem<tauri::Wry>));
    let listen_to = Submenu::with_items(app, "Listen to", true, &items)?;

    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, QUIT_ID, "Quit", true, None::<&str>)?;
    Menu::with_items(app, &[&following, &listen_to, &separator, &quit])
}

fn following_text(state: &State) -> String {
    match state.followed() {
        Some(session) => format!("Following: {}", session_label(session)),
        None => "Not playing".to_string(),
    }
}

fn session_label(session: &Session) -> String {
    let name = app_name(&session.app);
    match session.track.as_ref().map(|t| t.title.as_str()) {
        Some(title) if !title.is_empty() => format!("{name} - {title}"),
        _ => name,
    }
}

fn app_name(app: &SourceApp) -> String {
    match app {
        SourceApp::AppleMusic => "Apple Music".to_string(),
        SourceApp::Spotify => "Spotify".to_string(),
        SourceApp::Browser(name) | SourceApp::Other(name) => name.clone(),
    }
}
