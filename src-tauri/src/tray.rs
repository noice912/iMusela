use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    App,
};

const QUIT_ID: &str = "quit";

/// Adds the tray icon with a single Quit item. The tooltip is the product name from config.
pub fn install(app: &App) -> tauri::Result<()> {
    let quit = MenuItem::with_id(app, QUIT_ID, "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&quit])?;

    let mut tray = TrayIconBuilder::new().menu(&menu).on_menu_event(|app, event| {
        if event.id().as_ref() == QUIT_ID {
            app.exit(0);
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
