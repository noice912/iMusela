//! Which displays get a light and which one shows the lyrics. Pure logic: it
//! decides, something else opens windows.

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
    let wanted: Vec<Display> = wanted(displays, settings, active).into_iter().cloned().collect();
    reconcile_wanted(&wanted, open)
}

/// Compares the windows that should exist (one per display in `wanted`) with
/// the ones that do (`open`, each display as it was when its window was opened
/// or last moved).
pub fn reconcile_wanted(wanted: &[Display], open: &[Display]) -> Vec<WindowAction> {
    let mut actions = Vec::new();
    for display in wanted {
        match open.iter().find(|o| o.id == display.id) {
            None => actions.push(WindowAction::Open(display.clone())),
            Some(current) if current != display => actions.push(WindowAction::Move(display.clone())),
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

/// The display that shows the lyrics, if any does: the one the user chose,
/// else the main one, else the first. None when lyrics are switched off, when
/// there are none to show or when nothing plays. The light's own switches do
/// not matter here.
pub fn lyrics_display(
    displays: &[Display],
    settings: &Settings,
    main: Option<&str>,
    has_lyrics: bool,
    active: bool,
) -> Option<Display> {
    if !(settings.lyrics_on && has_lyrics && active) {
        return None;
    }
    chosen_display(displays, settings, main)
}

/// The display the user chose for the lyrics, else the main one, else the first.
fn chosen_display(displays: &[Display], settings: &Settings, main: Option<&str>) -> Option<Display> {
    let by_id = |id: Option<&str>| id.and_then(|id| displays.iter().find(|d| d.id == id));
    by_id(settings.lyrics_display.as_deref())
        .or_else(|| by_id(main))
        .or_else(|| displays.first())
        .cloned()
}

/// The display that shows the player, if any does: where the lyrics go,
/// whether or not they are switched on. None when the player is switched off,
/// when there is no song or when nothing plays.
pub fn player_display(
    displays: &[Display],
    settings: &Settings,
    main: Option<&str>,
    has_song: bool,
    active: bool,
) -> Option<Display> {
    if !(settings.player_on && has_song && active) {
        return None;
    }
    chosen_display(displays, settings, main)
}

/// Where the lyrics window goes: the lower right of `free`, the part of a
/// display that the taskbar leaves free. The window is see-through, so it only
/// needs to be as large as the lines can get.
pub fn lyrics_region(free: &Display) -> Display {
    let width = (u64::from(free.width) * 62 / 100) as u32;
    let height = (u64::from(free.height) * 46 / 100) as u32;
    Display {
        id: free.id.clone(),
        x: free.x + (free.width - width) as i32,
        y: free.y + (free.height - height) as i32,
        width,
        height,
        scale: free.scale,
    }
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

/// The display the big screen fills: the TV it is cast to (`cast`, a display
/// id) while that is connected, switched on or not; else the first that is not
/// the main one, or, with a single display, that one only when asked. `None`
/// when switched off.
pub fn stage_display(
    displays: &[Display],
    settings: &Settings,
    main: Option<&str>,
    cast: Option<&str>,
) -> Option<Display> {
    if let Some(tv) = cast.and_then(|id| displays.iter().find(|d| d.id == id)) {
        return Some(tv.clone());
    }
    if !settings.stage_on || displays.is_empty() {
        return None;
    }
    let main = main.filter(|id| displays.iter().any(|d| d.id == *id)).unwrap_or(&displays[0].id);
    displays
        .iter()
        .find(|d| d.id != main)
        .or_else(|| displays.iter().find(|d| d.id == main).filter(|_| settings.stage_here))
        .cloned()
}
