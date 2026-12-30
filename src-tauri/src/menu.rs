//! The menu bar at the top of a Mac's screen while iMusela is in front. It
//! does nothing of its own: each line is one the settings have too.

use tauri::menu::{AboutMetadata, Menu, MenuBuilder, MenuEvent, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Wry};

use crate::{overlays, stage, tray};

const SETTINGS: &str = "menu:settings";
const BIG_SCREEN: &str = "menu:big-screen";

pub fn build(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, label: &str, keys: Option<&str>| {
        let item = MenuItemBuilder::with_id(id, label);
        match keys {
            Some(keys) => item.accelerator(keys).build(app),
            None => item.build(app),
        }
    };
    let about = AboutMetadata { version: Some(app.package_info().version.to_string()), ..Default::default() };
    let own = SubmenuBuilder::new(app, "iMusela")
        .about(Some(about))
        .separator()
        .item(&item(SETTINGS, "Settings…", Some("Cmd+,"))?)
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        // The app's own way out, not the system's: it ends as "Quit" in the settings does.
        .item(&item(tray::QUIT_ID, "Quit iMusela", Some("Cmd+Q"))?)
        .build()?;
    // Without these, copying and pasting in the search field have no keys.
    let edit = SubmenuBuilder::new(app, "Edit").undo().redo().separator().cut().copy().paste().select_all().build()?;
    let window = SubmenuBuilder::new(app, "Window")
        .item(&item(BIG_SCREEN, "Big Screen", Some("Cmd+1"))?)
        .separator()
        .minimize()
        .close_window()
        .build()?;
    let mut help = SubmenuBuilder::new(app, "Help");
    for (id, label, _) in tray::ABOUT_PAGES {
        help = help.item(&item(id, label, None)?);
    }
    MenuBuilder::new(app).items(&[&own, &edit, &window, &help.build()?]).build()
}

pub fn chosen(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        SETTINGS => tray::open_settings(app),
        BIG_SCREEN => stage::bring_up(app),
        id => tray::choose(app, id),
    }
}

/// The icon in the Dock was clicked: what is open comes up, or the big screen does.
pub fn dock_clicked(app: &AppHandle) {
    if !crate::welcome::raise(app) {
        stage::bring_up(app);
        overlays::sync(app);
    }
}
