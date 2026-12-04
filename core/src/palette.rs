//! Turns album cover bytes into the two colours of the edge glow.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use serde::{Deserialize, Serialize};

use crate::media::Session;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Palette {
    pub primary: Rgb,
    pub secondary: Rgb,
}

pub const DEFAULT_PRIMARY: Rgb = Rgb(0xFF, 0x8A, 0x1F);
pub const DEFAULT_SECONDARY: Rgb = Rgb(0xFF, 0xC4, 0x6B);

impl Default for Palette {
    fn default() -> Self {
        Palette { primary: DEFAULT_PRIMARY, secondary: DEFAULT_SECONDARY }
    }
}

const ANALYSIS_SIZE: u32 = 64;
const BINS: usize = 36;
const BIN_DEGREES: f32 = 360.0 / BINS as f32;
const MIN_HUE_GAP: f32 = 30.0;
const MIN_LIGHTNESS: f32 = 0.45;
const MAX_LIGHTNESS: f32 = 0.70;
const MIN_SATURATION: f32 = 0.55;
/// Pixels less saturated or lighter/darker than this carry no weight.
const VIVID_MIN_SATURATION: f32 = 0.25;
const VIVID_MIN_LIGHTNESS: f32 = 0.12;
const VIVID_MAX_LIGHTNESS: f32 = 0.92;
/// Total vivid weight, as a share of all pixels, below which the cover has no usable colour.
const MIN_VIVID_SHARE: f32 = 0.03;
/// A secondary hue must carry at least this share of the primary's weight.
const MIN_SECONDARY_SHARE: f32 = 0.15;
const LIGHTER_SECONDARY_STEP: f32 = 0.15;

#[derive(Clone, Copy, Default)]
struct Bin {
    weight: f32,
    sin: f32,
    cos: f32,
    saturation: f32,
    lightness: f32,
}

impl Bin {
    fn add(&mut self, other: &Bin) {
        self.weight += other.weight;
        self.sin += other.sin;
        self.cos += other.cos;
        self.saturation += other.saturation;
        self.lightness += other.lightness;
    }

    fn hue(&self) -> f32 {
        self.sin.atan2(self.cos).to_degrees().rem_euclid(360.0)
    }
}

/// Picks the glow colours from cover image bytes. Never fails: anything
/// unreadable or without a vivid colour gives the default palette.
pub fn from_artwork(bytes: Option<&[u8]>) -> Palette {
    bytes.and_then(analyse).unwrap_or_default()
}

/// The picture's own colours, or `None` when it has no vivid colour (a dark
/// or grey frame of a video), so the caller can fall back to something better
/// than the default.
pub fn vivid(bytes: &[u8]) -> Option<Palette> {
    analyse(bytes)
}

fn analyse(bytes: &[u8]) -> Option<Palette> {
    vivid_image(&image::load_from_memory(bytes).ok()?)
}

/// As `vivid`, for a picture already read (one frame cut from a sheet of them).
pub fn vivid_image(img: &image::DynamicImage) -> Option<Palette> {
    let small = img.thumbnail(ANALYSIS_SIZE, ANALYSIS_SIZE).to_rgb8();
    let pixel_count = small.width() as f32 * small.height() as f32;
    if pixel_count == 0.0 {
        return None;
    }

    let mut bins = [Bin::default(); BINS];
    for p in small.pixels() {
        let (h, s, l) = rgb_to_hsl(p.0[0], p.0[1], p.0[2]);
        if s < VIVID_MIN_SATURATION || !(VIVID_MIN_LIGHTNESS..=VIVID_MAX_LIGHTNESS).contains(&l) {
            continue;
        }
        // Saturated, mid-lightness pixels count most.
        let weight = s * (1.0 - (2.0 * l - 1.0).abs());
        let rad = h.to_radians();
        let bin = &mut bins[((h / BIN_DEGREES) as usize).min(BINS - 1)];
        bin.weight += weight;
        bin.sin += weight * rad.sin();
        bin.cos += weight * rad.cos();
        bin.saturation += weight * s;
        bin.lightness += weight * l;
    }

    let total: f32 = bins.iter().map(|b| b.weight).sum();
    if total < MIN_VIVID_SHARE * pixel_count {
        return None;
    }

    // Primary: the heaviest bin, smoothed with its two neighbours.
    let best = (0..BINS).max_by(|&a, &b| bins[a].weight.total_cmp(&bins[b].weight))?;
    let mut primary = Bin::default();
    for offset in [BINS - 1, 0, 1] {
        primary.add(&bins[(best + offset) % BINS]);
    }
    let primary_hue = primary.hue();

    // Secondary: the heaviest remaining hue far enough from primary.
    let secondary = bins
        .iter()
        .filter(|b| {
            b.weight >= MIN_SECONDARY_SHARE * primary.weight
                && hue_distance(b.hue(), primary_hue) >= MIN_HUE_GAP
        })
        .max_by(|a, b| a.weight.total_cmp(&b.weight));

    let (primary_s, primary_l) = (primary.saturation / primary.weight, primary.lightness / primary.weight);
    let primary_rgb = to_glow(primary_hue, primary_s, primary_l);
    let secondary_rgb = match secondary {
        Some(b) => to_glow(b.hue(), b.saturation / b.weight, b.lightness / b.weight),
        None => {
            // Same hue, one step lighter. A primary already near the top of the
            // range goes one step darker instead, so the two never match.
            let base = clamp_lightness(primary_l);
            let stepped = if base + LIGHTER_SECONDARY_STEP <= MAX_LIGHTNESS {
                base + LIGHTER_SECONDARY_STEP
            } else {
                base - LIGHTER_SECONDARY_STEP
            };
            to_glow(primary_hue, primary_s, stepped)
        }
    };
    Some(Palette { primary: primary_rgb, secondary: secondary_rgb })
}

fn hue_distance(a: f32, b: f32) -> f32 {
    let d = (a - b).abs() % 360.0;
    d.min(360.0 - d)
}

fn clamp_lightness(l: f32) -> f32 {
    l.clamp(MIN_LIGHTNESS, MAX_LIGHTNESS)
}

/// Forces a colour into the range that reads as a glow, then converts it.
fn to_glow(h: f32, s: f32, l: f32) -> Rgb {
    hsl_to_rgb(h, s.clamp(MIN_SATURATION, 1.0), clamp_lightness(l))
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let d = max - min;
    if d == 0.0 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0, s, l)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Rgb {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match (h / 60.0) as u32 % 6 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let byte = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Rgb(byte(r), byte(g), byte(b))
}

/// Keeps the glow's colours in step with the followed song.
pub struct PaletteFollower {
    palette: Palette,
    /// The source the colours were last taken from.
    source: Option<String>,
    /// A fingerprint of the cover the colours came from.
    cover: Option<u64>,
}

impl Default for PaletteFollower {
    fn default() -> Self {
        Self::new()
    }
}

impl PaletteFollower {
    pub fn new() -> Self {
        PaletteFollower { palette: Palette::default(), source: None, cover: None }
    }

    pub fn palette(&self) -> Palette {
        self.palette
    }

    /// Takes the followed session (if any) and returns the new colours when they changed.
    ///
    /// The cover decides, not the title: the system can report the next song's
    /// title before its cover. A cover that goes missing keeps the colours it
    /// left, unless the source itself changed.
    pub fn follow(&mut self, session: Option<&Session>) -> Option<Palette> {
        let session = session?;
        let before = self.palette;
        let cover = session.track.as_ref().and_then(|track| track.artwork.as_deref());
        match cover {
            Some(bytes) => {
                let fingerprint = fingerprint(bytes);
                if self.cover != Some(fingerprint) {
                    self.palette = from_artwork(Some(bytes));
                    self.cover = Some(fingerprint);
                }
            }
            None if self.source.as_deref() != Some(session.id.as_str()) => {
                self.palette = Palette::default();
                self.cover = None;
            }
            None => {}
        }
        self.source = Some(session.id.clone());
        (self.palette != before).then_some(self.palette)
    }
}

fn fingerprint(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}
