//! Presets: the built-in ones (RigControl's Audio Controller's, less one
//! made for a particular headset) and the user's own.

use serde::{Deserialize, Serialize};

use super::{default_bands, Effects, EqMode, Sound, THIRD_OCTAVE};

/// The longest name a preset of the user's may have.
pub const MAX_NAME: usize = 40;

/// A saved state of the sheet: which equaliser, its bands and the effects.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Preset {
    pub name: String,
    pub mode: EqMode,
    pub bands: Vec<super::Band>,
    pub third_octave: Vec<f32>,
    pub effects: Effects,
}

impl Default for Preset {
    fn default() -> Self {
        Preset {
            name: String::new(),
            mode: EqMode::Ten,
            bands: default_bands(),
            third_octave: vec![0.0; THIRD_OCTAVE.len()],
            effects: Effects::default(),
        }
    }
}

/// A built-in preset on the 10 bands' starting centres.
fn made(name: &str, gains: [f32; 10], bass: u8, fidelity: u8, ambience: u8, surround: u8, dynamic: u8) -> Preset {
    let mut bands = default_bands();
    for (band, gain) in bands.iter_mut().zip(gains) {
        band.db = gain;
    }
    Preset {
        name: name.into(),
        bands,
        effects: Effects { bass, fidelity, ambience, surround, dynamic },
        ..Preset::default()
    }
}

/// The built-in presets, in the list's order.
pub fn built_in() -> Vec<Preset> {
    vec![
        made("Flat", [0.0; 10], 0, 0, 0, 0, 0),
        made("Music", [3.0, 2.0, 1.0, 0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 1.0], 20, 30, 10, 20, 30),
        made("Rock", [4.0, 3.0, 1.0, -1.0, -2.0, 0.0, 2.0, 3.0, 4.0, 3.0], 30, 30, 5, 20, 40),
        made("Pop", [-1.0, 1.0, 3.0, 4.0, 2.0, 0.0, -1.0, 1.0, 2.0, 2.0], 15, 25, 10, 15, 35),
        made("Hip-Hop", [5.0, 4.0, 2.0, 1.0, -1.0, -1.0, 1.0, 1.0, 2.0, 2.0], 50, 20, 5, 15, 40),
        made("Electronic", [4.0, 3.0, 1.0, 0.0, -2.0, 1.0, 0.0, 2.0, 4.0, 4.0], 40, 35, 10, 30, 45),
        made("Gaming", [2.0, 1.0, 0.0, -1.0, -1.0, 1.0, 3.0, 4.0, 3.0, 1.0], 10, 40, 0, 50, 30),
        made("Movies", [3.0, 2.0, 1.0, 0.0, 0.0, 1.0, 2.0, 2.0, 1.0, 0.0], 25, 20, 20, 40, 35),
        made("Voice & Podcast", [-6.0, -4.0, -2.0, 0.0, 2.0, 3.0, 3.0, 2.0, 0.0, -2.0], 0, 20, 0, 0, 20),
        made("Treble Clarity", [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 3.0, 4.0, 5.0], 0, 50, 0, 0, 10),
    ]
}

/// The preset called `name`: a built-in one first, then the user's.
pub fn find(sound: &Sound, name: &str) -> Option<Preset> {
    let name = name.trim();
    built_in()
        .into_iter()
        .chain(sound.own_presets.iter().cloned())
        .find(|preset| preset.name.eq_ignore_ascii_case(name))
}

/// Loads `preset`: its equaliser, bands and effects, and switches the
/// equaliser on.
pub fn apply(sound: &mut Sound, preset: &Preset) {
    sound.mode = preset.mode;
    match preset.mode {
        EqMode::Ten => sound.bands = preset.bands.clone(),
        EqMode::ThirtyOne => sound.third_octave = preset.third_octave.clone(),
    }
    sound.effects = preset.effects;
    sound.eq_on = true;
    sound.preset = Some(preset.name.clone());
    *sound = std::mem::take(sound).normalized();
}

/// Keeps the sheet as it is now as the user's preset `name`, replacing one
/// of the same name. Refused, with the reason, for a name that cannot be
/// used.
pub fn save(sound: &mut Sound, name: &str) -> Result<(), &'static str> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Type a name for the preset.");
    }
    if name.chars().count() > MAX_NAME {
        return Err("Preset names can be at most 40 characters.");
    }
    if name.chars().any(char::is_control) {
        return Err("Preset names can't contain line breaks.");
    }
    if built_in().iter().any(|preset| preset.name.eq_ignore_ascii_case(name)) {
        return Err("That's a built-in preset. Choose another name.");
    }
    let preset = Preset {
        name: name.to_string(),
        mode: sound.mode,
        bands: sound.bands.clone(),
        third_octave: sound.third_octave.clone(),
        effects: sound.effects,
    };
    match sound.own_presets.iter_mut().find(|own| own.name.eq_ignore_ascii_case(name)) {
        Some(own) => *own = preset,
        None => sound.own_presets.push(preset),
    }
    sound.preset = Some(name.to_string());
    Ok(())
}

/// Takes away the user's preset `name` (built-in ones stay).
pub fn delete(sound: &mut Sound, name: &str) {
    let name = name.trim();
    sound.own_presets.retain(|own| !own.name.eq_ignore_ascii_case(name));
    if sound.preset.as_deref().is_some_and(|current| current.eq_ignore_ascii_case(name)) {
        sound.preset = None;
    }
}
