//! Which displays get a light. Pure logic: it decides, something else opens windows.

use crate::settings::Settings;

/// One connected display, in physical pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Display {
    /// The system's name for the display; the key used in `Settings::displays_off`.
    pub id: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WindowAction {
    Open(Display),
    /// The display is the same one but its place, size or scaling changed.
    Move(Display),
    /// Close the light on the display with this id.
    Close(String),
}

/// Compares the lights that should exist with the ones that do.
///
/// `displays` is what is connected now, `open` is each display as it was when
/// its light was opened or last moved, and `active` says whether a song is playing.
pub fn reconcile(
    displays: &[Display],
    open: &[Display],
    settings: &Settings,
    active: bool,
) -> Vec<WindowAction> {
    let wanted = wanted(displays, settings, active);

    let mut actions = Vec::new();
    for display in &wanted {
        match open.iter().find(|o| o.id == display.id) {
            None => actions.push(WindowAction::Open((*display).clone())),
            Some(current) if current != *display => {
                actions.push(WindowAction::Move((*display).clone()))
            }
            Some(_) => {}
        }
    }
    for current in open {
        if !wanted.iter().any(|d| d.id == current.id) {
            actions.push(WindowAction::Close(current.id.clone()));
        }
    }
    actions
}

/// Whether any display should have a light right now. When none should, there
/// is nobody to show the music to, so nothing needs to listen to it either.
pub fn any_light_wanted(displays: &[Display], settings: &Settings, active: bool) -> bool {
    !wanted(displays, settings, active).is_empty()
}

/// The displays that should have a light: all of them while music plays and
/// the light is on, minus the ones switched off.
fn wanted<'a>(displays: &'a [Display], settings: &Settings, active: bool) -> Vec<&'a Display> {
    if active && settings.light_on {
        displays.iter().filter(|d| !settings.displays_off.contains(&d.id)).collect()
    } else {
        Vec::new()
    }
}
