//! The Sound sheet's rules: the equaliser's bands, the five effects and what
//! they become as filters. Equalizer APO does the sound itself; this only
//! decides what to ask it for (see `apo`). Ported from RigControl's Audio
//! Controller, which the same person wrote.

pub mod ambience;
pub mod apo;
pub mod files;
pub mod mirror;
pub mod presets;
#[cfg(windows)]
pub mod windows;

use serde::{Deserialize, Serialize};

/// Where the 10 bands start: FXSound's layout, each one movable.
pub const TEN_BAND_DEFAULTS: [f64; 10] =
    [32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];

/// The 31 ISO third-octave centres, 20 Hz to 20 kHz.
pub const THIRD_OCTAVE: [f64; 31] = [
    20.0, 25.0, 31.5, 40.0, 50.0, 63.0, 80.0, 100.0, 125.0, 160.0, 200.0, 250.0, 315.0, 400.0, 500.0,
    630.0, 800.0, 1000.0, 1250.0, 1600.0, 2000.0, 2500.0, 3150.0, 4000.0, 5000.0, 6300.0, 8000.0,
    10000.0, 12500.0, 16000.0, 20000.0,
];

/// How wide each of the 10 bands is.
pub const TEN_BAND_Q: f64 = 1.0;
/// A third of an octave: √(2^⅓) / (2^⅓ − 1).
pub const THIRD_OCTAVE_Q: f64 = 4.32;
pub const MIN_DB: f32 = -24.0;
pub const MAX_DB: f32 = 24.0;
pub const MIN_HZ: f64 = 20.0;
pub const MAX_HZ: f64 = 20000.0;
/// Two of the 10 bands are always at least this far apart.
const BAND_SPACING_HZ: f64 = 1.0;
/// A band this close to 0 dB gets no filter.
const FLAT_DB: f64 = 0.01;
/// An effect slider's top, and an Also play on volume's.
pub const MAX_LEVEL: u8 = 100;
/// The most an Also play on output can be held back, in milliseconds.
pub const MAX_DELAY_MS: u16 = 500;

/// An output Also play on copies the music to, kept even while it is
/// unticked or not connected.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct AlsoOutput {
    /// Windows' endpoint id.
    pub id: String,
    /// Its name when it was last seen, for when it is not connected.
    pub name: String,
    pub ticked: bool,
    /// How far it is held back, 0 to 500 ms, to line it up with the others.
    pub delay_ms: u16,
    /// 0 to 100 percent.
    pub volume: u8,
}

impl Default for AlsoOutput {
    fn default() -> Self {
        AlsoOutput { id: String::new(), name: String::new(), ticked: true, delay_ms: 0, volume: MAX_LEVEL }
    }
}

/// A playback device that is on.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Output {
    /// Windows' endpoint id, lower case.
    pub id: String,
    pub name: String,
    pub channels: u16,
    /// Its sample rate, in hertz.
    pub rate: u32,
    /// A virtual cable or other software device: never a copy's output.
    pub virtual_device: bool,
}

/// Whether a playback device's name is a virtual one's: VB-Audio's cables
/// and the other virtual devices RigControl knows by name.
pub fn is_virtual_name(name: &str) -> bool {
    const PRODUCTS: [&str; 6] = ["vb-audio", "hi-fi cable", "voicemod", "voicemeeter", "steam streaming", "dummy output"];
    let name = name.trim().to_ascii_lowercase();
    name.starts_with("cable") || PRODUCTS.iter().any(|product| name.contains(product))
}

/// One band of the equaliser.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub hz: f64,
    pub db: f32,
}

/// Which equaliser the sheet shows and applies.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum EqMode {
    /// 10 bands whose centres can be moved.
    #[default]
    Ten,
    /// 31 fixed third-octave bands.
    ThirtyOne,
}

/// The five effect sliders, each 0 to 100 (0 is off).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Effects {
    pub bass: u8,
    pub fidelity: u8,
    pub ambience: u8,
    pub surround: u8,
    pub dynamic: u8,
}

/// Everything the Sound sheet keeps.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Sound {
    /// The speakers or headphones it is for (a Windows endpoint id).
    pub device: Option<String>,
    /// The sheet's switch: the equaliser and the effects together.
    pub eq_on: bool,
    pub mode: EqMode,
    /// The 10 bands, strictly increasing.
    pub bands: Vec<Band>,
    /// The 31 third-octave gains.
    pub third_octave: Vec<f32>,
    pub effects: Effects,
    /// The preset loaded last, while nothing has changed since.
    pub preset: Option<String>,
    pub own_presets: Vec<presets::Preset>,
    /// Also play on's switch.
    pub also_on: bool,
    /// The outputs Also play on has been told about, in the order ticked.
    pub also_outputs: Vec<AlsoOutput>,
}

impl Default for Sound {
    fn default() -> Self {
        Sound {
            device: None,
            eq_on: false,
            mode: EqMode::Ten,
            bands: default_bands(),
            third_octave: vec![0.0; THIRD_OCTAVE.len()],
            effects: Effects::default(),
            preset: None,
            own_presets: Vec::new(),
            also_on: false,
            also_outputs: Vec::new(),
        }
    }
}

impl Sound {
    /// Every value brought into range and whatever is missing filled in;
    /// what is already valid is kept as it is.
    pub fn normalized(mut self) -> Sound {
        self.bands = normal_bands(&self.bands);
        self.third_octave.resize(THIRD_OCTAVE.len(), 0.0);
        for gain in &mut self.third_octave {
            *gain = clamp_gain(*gain);
        }
        self.effects = self.effects.clamped();
        for preset in &mut self.own_presets {
            preset.bands = normal_bands(&preset.bands);
            preset.third_octave.resize(THIRD_OCTAVE.len(), 0.0);
            for gain in &mut preset.third_octave {
                *gain = clamp_gain(*gain);
            }
            preset.effects = preset.effects.clamped();
        }
        self.also_outputs = mirror::normal_outputs(&self.also_outputs);
        self
    }
}

impl Effects {
    fn clamped(self) -> Effects {
        let level = |value: u8| value.min(MAX_LEVEL);
        Effects {
            bass: level(self.bass),
            fidelity: level(self.fidelity),
            ambience: level(self.ambience),
            surround: level(self.surround),
            dynamic: level(self.dynamic),
        }
    }
}

/// The 10 bands flat, on their starting centres.
pub fn default_bands() -> Vec<Band> {
    TEN_BAND_DEFAULTS.iter().map(|&hz| Band { hz, db: 0.0 }).collect()
}

/// 10 valid bands from what was kept: gains clamped; centres kept when
/// they are whole hertz in range and strictly increasing, else put back
/// where they start.
fn normal_bands(bands: &[Band]) -> Vec<Band> {
    let mut normal = default_bands();
    for (band, kept) in normal.iter_mut().zip(bands) {
        band.db = clamp_gain(kept.db);
    }
    if bands.len() == normal.len() {
        let centres: Vec<f64> = bands.iter().map(|band| band.hz.round()).collect();
        let in_range = centres.iter().all(|hz| hz.is_finite() && (MIN_HZ..=MAX_HZ).contains(hz));
        let rising = centres.windows(2).all(|pair| pair[1] - pair[0] >= BAND_SPACING_HZ);
        if in_range && rising {
            for (band, hz) in normal.iter_mut().zip(centres) {
                band.hz = hz;
            }
        }
    }
    normal
}

/// −24 to +24 dB; not a number is 0.
pub fn clamp_gain(db: f32) -> f32 {
    if db.is_nan() {
        0.0
    } else {
        db.clamp(MIN_DB, MAX_DB)
    }
}

/// Where band `index` may sit: whole hertz, 20 Hz to 20 kHz, and at least
/// 1 Hz from its neighbours. Not a number keeps where it is.
pub fn clamp_frequency(bands: &[Band], index: usize, hz: f64) -> f64 {
    let current = bands[index].hz;
    let hz = if hz.is_finite() { hz } else { current };
    let low = if index == 0 { MIN_HZ } else { bands[index - 1].hz + BAND_SPACING_HZ };
    let high = if index + 1 == bands.len() { MAX_HZ } else { bands[index + 1].hz - BAND_SPACING_HZ };
    let low = MIN_HZ.max(low.ceil());
    let high = MAX_HZ.min(high.floor());
    if low > high {
        return current;
    }
    hz.round().clamp(low, high)
}

/// One change from the Sound sheet.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum SoundChange {
    /// The speakers or headphones it is for.
    Device { id: String },
    /// The sheet's switch.
    EqOn { on: bool },
    Mode { mode: EqMode },
    /// One of the 10 bands: its gain, and its centre when it was moved.
    Band {
        index: usize,
        #[serde(default)]
        hz: Option<f64>,
        db: f32,
    },
    /// One of the 31 third-octave bands.
    ThirdOctave { index: usize, db: f32 },
    /// An effect by name (bass, fidelity, ambience, surround, dynamic).
    Effect { name: String, level: u8 },
    Preset { name: String },
    SavePreset { name: String },
    DeletePreset { name: String },
    /// Also play on's switch.
    AlsoOn { on: bool },
    /// An output for Also play on, added the first time: what is given is set.
    AlsoOutput {
        id: String,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        ticked: Option<bool>,
        #[serde(default)]
        delay_ms: Option<u16>,
        #[serde(default)]
        volume: Option<u8>,
    },
}

/// Makes `change` to `sound`, or says why it can't. A change to a band, the
/// mode or an effect means the loaded preset no longer holds.
pub fn change(sound: &mut Sound, change: SoundChange) -> Result<(), &'static str> {
    match change {
        SoundChange::Device { id } => sound.device = Some(id.trim().to_ascii_lowercase()),
        SoundChange::EqOn { on } => sound.eq_on = on,
        SoundChange::Mode { mode } => {
            if sound.mode != mode {
                sound.mode = mode;
                sound.preset = None;
            }
        }
        SoundChange::Band { index, hz, db } => {
            if index >= sound.bands.len() {
                return Err("No such band.");
            }
            if let Some(hz) = hz {
                sound.bands[index].hz = clamp_frequency(&sound.bands, index, hz);
            }
            sound.bands[index].db = clamp_gain(db);
            sound.preset = None;
        }
        SoundChange::ThirdOctave { index, db } => {
            let gain = sound.third_octave.get_mut(index).ok_or("No such band.")?;
            *gain = clamp_gain(db);
            sound.preset = None;
        }
        SoundChange::Effect { name, level } => {
            let effects = &mut sound.effects;
            let slot = match name.as_str() {
                "bass" => &mut effects.bass,
                "fidelity" => &mut effects.fidelity,
                "ambience" => &mut effects.ambience,
                "surround" => &mut effects.surround,
                "dynamic" => &mut effects.dynamic,
                _ => return Err("No such effect."),
            };
            *slot = level.min(MAX_LEVEL);
            sound.preset = None;
        }
        SoundChange::Preset { name } => {
            let preset = presets::find(sound, &name).ok_or("No such preset.")?;
            presets::apply(sound, &preset);
        }
        SoundChange::SavePreset { name } => presets::save(sound, &name)?,
        SoundChange::DeletePreset { name } => presets::delete(sound, &name),
        SoundChange::AlsoOn { on } => sound.also_on = on,
        SoundChange::AlsoOutput { id, name, ticked, delay_ms, volume } => {
            let id = id.trim().to_ascii_lowercase();
            if id.is_empty() {
                return Err("No such output.");
            }
            let at = match sound.also_outputs.iter().position(|kept| kept.id.eq_ignore_ascii_case(&id)) {
                Some(at) => at,
                None => {
                    sound.also_outputs.push(AlsoOutput { id, ..AlsoOutput::default() });
                    sound.also_outputs.len() - 1
                }
            };
            let kept = &mut sound.also_outputs[at];
            if let Some(name) = name {
                kept.name = name.trim().to_string();
            }
            if let Some(ticked) = ticked {
                kept.ticked = ticked;
            }
            if let Some(delay_ms) = delay_ms {
                kept.delay_ms = delay_ms.min(MAX_DELAY_MS);
            }
            if let Some(volume) = volume {
                kept.volume = volume.min(MAX_LEVEL);
            }
        }
    }
    Ok(())
}

/// Takes RigControl's equaliser as the sheet's own and switches it on. Its
/// effects stay as they are: RigControl's cannot be read back.
pub fn import(sound: &mut Sound, imported: &apo::Imported) {
    sound.mode = imported.mode;
    match imported.mode {
        EqMode::Ten => sound.bands = imported.bands.clone(),
        EqMode::ThirtyOne => sound.third_octave = imported.third_octave.clone(),
    }
    sound.eq_on = true;
    sound.preset = None;
    *sound = std::mem::take(sound).normalized();
}

/// What kind of filter.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum FilterKind {
    Peaking,
    LowShelf,
    HighShelf,
}

/// One filter, as Equalizer APO and the sheet's curve both take it.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
pub struct Filter {
    pub kind: FilterKind,
    pub hz: f64,
    pub db: f64,
    pub q: f64,
}

/// What the effects add, at full: the shelves' Q and the levels from the
/// Audio Controller's Effects panel.
// Written as 0.7071 in the file, exactly as RigControl writes it.
#[allow(clippy::approx_constant)]
const SHELF_Q: f64 = 0.7071;
const BASS_HZ: f64 = 100.0;
const BASS_MAX_DB: f64 = 12.0;
const FIDELITY_SHELF_HZ: f64 = 6000.0;
const FIDELITY_SHELF_MAX_DB: f64 = 8.0;
const FIDELITY_PEAK_HZ: f64 = 12000.0;
const FIDELITY_PEAK_Q: f64 = 1.0;
const FIDELITY_PEAK_MAX_DB: f64 = 4.0;
const DYNAMIC_LOW_HZ: f64 = 100.0;
const DYNAMIC_LOW_MAX_DB: f64 = 6.0;
const DYNAMIC_HIGH_HZ: f64 = 8000.0;
const DYNAMIC_HIGH_MAX_DB: f64 = 4.0;
const SURROUND_MAX_WIDTH: f64 = 0.5;
pub const AMBIENCE_MAX_WET: f64 = 0.35;

/// The whole sheet as filters: the bands, the effects' filters, how wide
/// Surround spreads and how much of Ambience's reverb is mixed in.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Fx {
    pub eq: Vec<Filter>,
    pub effects: Vec<Filter>,
    pub surround_width: f64,
    pub ambience_wet: f64,
    /// Ambience's slider, for its impulse file.
    pub ambience_level: u8,
}

impl Fx {
    /// Nothing at all.
    pub fn neutral() -> Fx {
        Fx { eq: Vec::new(), effects: Vec::new(), surround_width: 0.0, ambience_wet: 0.0, ambience_level: 0 }
    }

    pub fn from(sound: &Sound) -> Fx {
        if !sound.eq_on {
            return Fx::neutral();
        }
        let eq = match sound.mode {
            EqMode::Ten => peaking(sound.bands.iter().map(|band| (band.hz, band.db)), TEN_BAND_Q),
            EqMode::ThirtyOne => peaking(THIRD_OCTAVE.iter().copied().zip(sound.third_octave.iter().copied()), THIRD_OCTAVE_Q),
        };
        let levels = sound.effects.clamped();
        let mut effects = Vec::new();
        let mut add = |kind, hz, db: f64, q| {
            if db != 0.0 {
                effects.push(Filter { kind, hz, db, q });
            }
        };
        add(FilterKind::LowShelf, BASS_HZ, scale(levels.bass, BASS_MAX_DB, 3), SHELF_Q);
        add(FilterKind::HighShelf, FIDELITY_SHELF_HZ, scale(levels.fidelity, FIDELITY_SHELF_MAX_DB, 3), SHELF_Q);
        add(FilterKind::Peaking, FIDELITY_PEAK_HZ, scale(levels.fidelity, FIDELITY_PEAK_MAX_DB, 3), FIDELITY_PEAK_Q);
        add(FilterKind::LowShelf, DYNAMIC_LOW_HZ, scale(levels.dynamic, DYNAMIC_LOW_MAX_DB, 3), SHELF_Q);
        add(FilterKind::HighShelf, DYNAMIC_HIGH_HZ, scale(levels.dynamic, DYNAMIC_HIGH_MAX_DB, 3), SHELF_Q);
        Fx {
            eq,
            effects,
            surround_width: scale(levels.surround, SURROUND_MAX_WIDTH, 4),
            ambience_wet: scale(levels.ambience, AMBIENCE_MAX_WET, 4),
            ambience_level: levels.ambience,
        }
    }

    /// The level taken off first, so the biggest boost cannot clip: the
    /// largest band boost plus the effects' (their low shelves stacked,
    /// their top end stacked, or Surround's, whichever is most).
    pub fn auto_preamp_db(&self) -> f64 {
        let band = self.eq.iter().fold(0.0_f64, |most, filter| most.max(filter.db));
        let (low, high) = self.effects.iter().fold((0.0, 0.0), |(low, high), filter| match filter.kind {
            FilterKind::LowShelf => (low + filter.db.max(0.0), high),
            _ => (low, high + filter.db.max(0.0)),
        });
        let surround = if self.surround_width > 0.0 { 20.0 * (1.0 + self.surround_width).log10() } else { 0.0 };
        let effects = round(low.max(high).max(surround), 3);
        let total = band + effects;
        if total > 0.0 {
            -round(total, 3)
        } else {
            0.0
        }
    }

    pub fn is_neutral(&self) -> bool {
        self.eq.is_empty() && self.effects.is_empty() && self.surround_width == 0.0 && self.ambience_wet == 0.0
    }
}

fn peaking(bands: impl Iterator<Item = (f64, f32)>, q: f64) -> Vec<Filter> {
    bands
        .map(|(hz, db)| (hz, f64::from(clamp_gain(db))))
        .filter(|(_, db)| db.abs() >= FLAT_DB)
        .map(|(hz, db)| Filter { kind: FilterKind::Peaking, hz, db, q })
        .collect()
}

/// `level` percent of `full`, rounded to `places` decimals.
fn scale(level: u8, full: f64, places: i32) -> f64 {
    round(f64::from(level.min(MAX_LEVEL)) / 100.0 * full, places)
}

/// Rounded to `places` decimals, halves away from zero.
fn round(value: f64, places: i32) -> f64 {
    let factor = 10_f64.powi(places);
    (value * factor).round() / factor
}
