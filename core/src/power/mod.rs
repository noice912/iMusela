//! Being easy on the computer: the facts that matter (battery, Energy Saver,
//! something full screen) and the rules that turn them, with the user's
//! settings, into what the light and the icon should do. The rules are pure;
//! the facts come from the operating system through `PowerSource`.

pub mod fullscreen;
#[cfg(windows)]
pub mod windows;
/// This system's power notices; a Mac build adds `macos.rs` with the same name.
#[cfg(windows)]
pub use windows::WindowsPowerSource as SystemPowerSource;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "macos")]
pub use macos::MacPowerSource as SystemPowerSource;

use std::sync::mpsc::Sender;

use crate::displays::Display;
use crate::settings::{CalmMode, Settings};

/// What the system says right now. The default is the safe guess for a machine
/// that reports nothing: plugged in, Energy Saver off, nothing full screen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PowerFacts {
    pub on_battery: bool,
    pub energy_saver: bool,
    /// The ids of the displays that have something full screen in front.
    pub fullscreen: Vec<String>,
}

pub trait PowerSource {
    fn facts(&self) -> PowerFacts;
    /// Sends the facts once now, then again whenever they change. No polling.
    fn subscribe(&self, tx: Sender<PowerFacts>);
}

/// How much one display's light may do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Quality {
    Full,
    /// 30 frames a second and no swell on the beat.
    Calm,
    /// No light at all: something full screen is in front.
    Hidden,
}

/// What the icon by the clock shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IconMode {
    /// The app's own icon.
    App,
    /// The cover with a ring that does not move.
    Still,
    /// The cover with a ring that beats.
    Beating,
}

pub fn quality(facts: &PowerFacts, settings: &Settings, display_id: &str) -> Quality {
    if settings.hide_for_fullscreen && facts.fullscreen.iter().any(|id| id == display_id) {
        Quality::Hidden
    } else if is_calm(facts, settings) {
        Quality::Calm
    } else {
        Quality::Full
    }
}

/// Whether lights that are showing run in their calmer mode.
pub fn is_calm(facts: &PowerFacts, settings: &Settings) -> bool {
    match settings.calm {
        CalmMode::Always => true,
        CalmMode::Never => false,
        CalmMode::Auto => facts.on_battery || facts.energy_saver,
    }
}

/// The displays that may show a light: all but the hidden ones, in the same order.
pub fn showing(displays: &[Display], facts: &PowerFacts, settings: &Settings) -> Vec<Display> {
    displays
        .iter()
        .filter(|display| quality(facts, settings, &display.id) != Quality::Hidden)
        .cloned()
        .collect()
}

/// `active` is "music played in the last ten seconds", `playing` is "it plays
/// right now", and `primary` is the display that carries the taskbar.
pub fn icon_mode(
    facts: &PowerFacts,
    settings: &Settings,
    active: bool,
    playing: bool,
    primary: Option<&str>,
) -> IconMode {
    if !settings.icon_on || !active {
        return IconMode::App;
    }
    let full = match primary {
        Some(id) => quality(facts, settings, id) == Quality::Full,
        None => !is_calm(facts, settings),
    };
    if playing && full {
        IconMode::Beating
    } else {
        IconMode::Still
    }
}
