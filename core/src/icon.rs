//! The icon by the clock while a song plays: the cover as a disc, with a ring
//! around it that thickens on the beat. Pure: pictures in, pixels out.

use image::imageops;

use crate::audio::BeatFrame;
use crate::palette::{Palette, Rgb};

/// The icon is this many pixels wide and high.
pub const ICON_SIZE: u32 = 32;
/// How many thicknesses the ring has, from resting (0) to a beat (the last).
pub const RING_STEPS: u8 = 8;

/// The cover is shrunk to a square this wide and shown as a disc inside it.
const COVER_SIZE: u32 = 22;
const DISC_RADIUS: f32 = 10.0;
/// The ring starts here and reaches from its resting width to the icon's edge.
const RING_INNER: f32 = 11.5;
const RING_OUTER_REST: f32 = 13.0;
const RING_OUTER_TOP: f32 = 15.0;
/// The ring is a little fainter at rest than on a beat.
const RING_REST_STRENGTH: f32 = 0.7;

/// Frames between two drawings: 60 a second in, at most 15 a second out.
const FRAMES_PER_DRAWING: u32 = 4;
/// The ring falls back to rest over this many frames (200 ms).
const FALL_FRAMES: f32 = 12.0;

/// The longest song name the icon's tooltip shows, in letters; fewer when
/// the lines under it need the room (see `fit_tooltip`).
pub const TOOLTIP_CHARS: usize = 100;

/// What the icon's tooltip says of the song: "Title - Artist" (or the title
/// alone), passed through `shown` (safe mode's masking) and cut to size,
/// with "Paused" on a line of its own while the song waits. Nothing for a
/// song with no title.
pub fn tooltip(title: &str, artist: &str, playing: bool, shown: impl Fn(&str) -> String) -> Option<String> {
    if title.is_empty() {
        return None;
    }
    let name = if artist.is_empty() { title.to_string() } else { format!("{title} - {artist}") };
    let name: String = shown(&name).chars().take(TOOLTIP_CHARS).collect();
    Some(if playing { name } else { format!("{name}\nPaused") })
}

/// How much of a tooltip Windows keeps, in its own units (UTF-16: most
/// letters take one, an emoji two), its end mark aside. Past it, the end of
/// the text was lost, and the end mark with it.
pub const TOOLTIP_UNITS: usize = 127;

/// `text` with `under` on a line below it, made to fit what Windows keeps:
/// the first line (the song's name) gives way so the lines under it stay
/// whole, and anything still too long is cut at the end.
pub fn fit_tooltip(text: &str, under: Option<&str>) -> String {
    let (first, rest) = text.split_once('\n').map_or((text, None), |(first, rest)| (first, Some(rest)));
    let below: String = rest.into_iter().chain(under).map(|line| format!("\n{line}")).collect();
    let room = TOOLTIP_UNITS.saturating_sub(below.encode_utf16().count());
    let mut fitted = within(first, room);
    fitted.push_str(&below);
    within(&fitted, TOOLTIP_UNITS)
}

/// As much of `text` as takes no more than `units`, never half a letter.
fn within(text: &str, units: usize) -> String {
    let mut used = 0;
    text.chars()
        .take_while(|c| {
            used += c.len_utf16();
            used <= units
        })
        .collect()
}

/// One song's icon, ready to be drawn at any ring step.
pub struct IconArt {
    /// The disc alone, as red, green, blue and opacity.
    disc: Vec<u8>,
    ring: Rgb,
}

impl IconArt {
    /// `cover` is the picture as the player gave it (PNG or JPEG bytes).
    /// Without one, or with bytes that are not a picture, the disc is filled
    /// with the palette's second colour.
    pub fn new(cover: Option<&[u8]>, palette: Palette) -> IconArt {
        let cover = cover.and_then(shrink);
        let offset = (ICON_SIZE - COVER_SIZE) / 2;
        let mut disc = vec![0u8; (ICON_SIZE * ICON_SIZE * 4) as usize];
        for y in 0..ICON_SIZE {
            for x in 0..ICON_SIZE {
                let opacity = (DISC_RADIUS + 0.5 - from_middle(x, y)).clamp(0.0, 1.0);
                if opacity <= 0.0 {
                    continue;
                }
                let colour = match &cover {
                    Some(cover) => {
                        let at = |v: u32| v.saturating_sub(offset).min(COVER_SIZE - 1);
                        cover.get_pixel(at(x), at(y)).0
                    }
                    None => [palette.secondary.0, palette.secondary.1, palette.secondary.2],
                };
                put(&mut disc, x, y, colour, opacity);
            }
        }
        IconArt { disc, ring: palette.primary }
    }

    /// The icon at one ring step, as red, green, blue and opacity for each
    /// pixel, row by row. A step past the last counts as the last.
    pub fn frame(&self, step: u8) -> Vec<u8> {
        let top = (RING_STEPS - 1) as f32;
        let beat = (step as f32).min(top) / top;
        let outer = RING_OUTER_REST + (RING_OUTER_TOP - RING_OUTER_REST) * beat;
        let strength = RING_REST_STRENGTH + (1.0 - RING_REST_STRENGTH) * beat;
        let colour = [self.ring.0, self.ring.1, self.ring.2];

        let mut frame = self.disc.clone();
        for y in 0..ICON_SIZE {
            for x in 0..ICON_SIZE {
                let distance = from_middle(x, y);
                let covered = (distance - RING_INNER + 0.5).clamp(0.0, 1.0)
                    * (outer - distance + 0.5).clamp(0.0, 1.0);
                if covered > 0.0 {
                    put(&mut frame, x, y, colour, covered * strength);
                }
            }
        }
        frame
    }
}

/// The middle square of the picture, shrunk to the size the disc needs.
fn shrink(bytes: &[u8]) -> Option<image::RgbImage> {
    let picture = image::load_from_memory(bytes).ok()?.to_rgb8();
    let side = picture.width().min(picture.height());
    if side == 0 {
        return None;
    }
    let left = (picture.width() - side) / 2;
    let top = (picture.height() - side) / 2;
    let square = imageops::crop_imm(&picture, left, top, side, side).to_image();
    Some(imageops::thumbnail(&square, COVER_SIZE, COVER_SIZE))
}

/// The Dock's picture is this wide, the cover in it this wide, with corners
/// this round: the shape every icon in a Mac's Dock has.
const DOCK_SIZE: u32 = 256;
const DOCK_COVER: u32 = 206;
const DOCK_CORNER: f32 = 46.0;

/// The cover as a picture (PNG) for the Dock of a Mac. Nothing for a cover
/// that cannot be read.
pub fn dock_picture(cover: &[u8]) -> Option<Vec<u8>> {
    let picture = image::load_from_memory(cover).ok()?.to_rgb8();
    let side = picture.width().min(picture.height());
    if side == 0 {
        return None;
    }
    let square = imageops::crop_imm(&picture, (picture.width() - side) / 2, (picture.height() - side) / 2, side, side);
    let small = imageops::thumbnail(&square.to_image(), DOCK_COVER, DOCK_COVER);
    let edge = (DOCK_SIZE - DOCK_COVER) / 2;
    // How far a pixel is into the corner's square, on either axis.
    let into = |at: u32| {
        let at = at as f32 + 0.5;
        (DOCK_CORNER - at).max(at - (DOCK_COVER as f32 - DOCK_CORNER)).max(0.0)
    };
    let mut icon = image::RgbaImage::new(DOCK_SIZE, DOCK_SIZE);
    for (x, y, pixel) in small.enumerate_pixels() {
        let shown = (DOCK_CORNER - into(x).hypot(into(y)) + 0.5).clamp(0.0, 1.0);
        let [r, g, b] = pixel.0;
        icon.put_pixel(x + edge, y + edge, image::Rgba([r, g, b, (shown * 255.0) as u8]));
    }
    let mut png = std::io::Cursor::new(Vec::new());
    icon.write_to(&mut png, image::ImageFormat::Png).ok()?;
    Some(png.into_inner())
}

/// How far a pixel's middle is from the icon's middle.
fn from_middle(x: u32, y: u32) -> f32 {
    let middle = (ICON_SIZE as f32 - 1.0) / 2.0;
    ((x as f32 - middle).powi(2) + (y as f32 - middle).powi(2)).sqrt()
}

fn put(pixels: &mut [u8], x: u32, y: u32, colour: [u8; 3], opacity: f32) {
    let at = ((y * ICON_SIZE + x) * 4) as usize;
    pixels[at..at + 3].copy_from_slice(&colour);
    pixels[at + 3] = (opacity * 255.0).round() as u8;
}

/// Turns the beat into ring steps, sparingly.
pub struct IconBeat {
    /// 1 on a beat, falling to 0.
    swell: f32,
    shown: u8,
    since_drawn: u32,
}

impl IconBeat {
    pub fn new() -> IconBeat {
        IconBeat { swell: 0.0, shown: 0, since_drawn: FRAMES_PER_DRAWING }
    }

    /// Takes one sixtieth of a second of music. Returns the ring step to draw
    /// when it changed, at most 15 times a second.
    pub fn push(&mut self, frame: BeatFrame) -> Option<u8> {
        if frame.onset {
            self.swell = 1.0;
        }
        let step = (self.swell * (RING_STEPS - 1) as f32).round() as u8;
        let draw = step != self.shown && self.since_drawn >= FRAMES_PER_DRAWING;
        if draw {
            self.shown = step;
            self.since_drawn = 0;
        }
        self.since_drawn = self.since_drawn.saturating_add(1);
        self.swell = (self.swell - 1.0 / FALL_FRAMES).max(0.0);
        draw.then_some(step)
    }
}

impl Default for IconBeat {
    fn default() -> Self {
        Self::new()
    }
}
