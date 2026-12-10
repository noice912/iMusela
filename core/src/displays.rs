//! Which displays get a light and which one shows the lyrics. Pure logic: it
//! decides, something else opens windows.

use crate::settings::{Settings, WindowPlace};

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

/// The display the big screen opens on in a window of its own: the only
/// monitor (the main one, whatever `_main` says), when the big screen is on
/// and not asked to cover it, and nothing is cast to a TV.
pub fn stage_window_display(
    displays: &[Display],
    settings: &Settings,
    _main: Option<&str>,
    cast: Option<&str>,
) -> Option<Display> {
    if !settings.stage_on || !settings.stage_window || settings.stage_here || displays.len() != 1 {
        return None;
    }
    if cast.is_some_and(|id| displays.iter().any(|d| d.id == id)) {
        return None;
    }
    Some(displays[0].clone())
}

/// The smallest window the big screen's page is made for, in logical pixels.
const SMALLEST: (f64, f64) = (900.0, 560.0);

/// Where the big screen's window opens within `free` (the part of the
/// monitor the taskbar leaves free): where it was left, brought inside the
/// screen, when some of it is on the screen; else three quarters of the
/// screen in the middle, and never smaller than the page is made for.
pub fn stage_window_place(free: &Display, left: Option<&WindowPlace>) -> Display {
    let at = |x: i32, y: i32, width: u32, height: u32| Display { x, y, width, height, ..free.clone() };
    let fit = |width: u32, height: u32| (width.min(free.width), height.min(free.height));
    let right = free.x + free.width as i32;
    let bottom = free.y + free.height as i32;
    if let Some(left) = left {
        let seen = left.x < right && left.x + left.width as i32 > free.x && left.y < bottom && left.y + left.height as i32 > free.y;
        if seen && left.width > 0 && left.height > 0 {
            let (width, height) = fit(left.width, left.height);
            let x = left.x.clamp(free.x, right - width as i32);
            let y = left.y.clamp(free.y, bottom - height as i32);
            return at(x, y, width, height);
        }
    }
    let smallest = |logical: f64| (logical * free.scale).round() as u32;
    let (width, height) = fit(
        (free.width * 3 / 4).max(smallest(SMALLEST.0)),
        (free.height * 3 / 4).max(smallest(SMALLEST.1)),
    );
    at(free.x + (free.width - width) as i32 / 2, free.y + (free.height - height) as i32 / 2, width, height)
}
