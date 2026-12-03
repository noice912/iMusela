//! The moving wallpaper: where it goes, and the picture it is made of. Pure:
//! something else opens the windows.

use std::io::Cursor;

use image::imageops::{self, FilterType};
use image::ImageFormat;

use crate::displays::Display;
use crate::picture::data_url;
use crate::settings::Settings;

/// The soft cover's side, in pixels. Shown across a whole display, a picture
/// this small is a smooth wash of the cover's colours.
pub const SOFT_COVER_SIDE: u32 = 24;

/// How much the small picture is blurred on top, in its own pixels.
const BLUR: f32 = 1.6;

/// The displays that get the wallpaper: every one in `showing` (those without
/// something full screen in front), while music is on, the switch is on and
/// there is a cover to make it from. The light's per-display switches are the
/// light's own and do not count here.
pub fn wallpaper_displays(
    showing: &[Display],
    settings: &Settings,
    has_cover: bool,
    active: bool,
) -> Vec<Display> {
    if settings.wallpaper_on && has_cover && active {
        showing.to_vec()
    } else {
        Vec::new()
    }
}

/// The cover made tiny and blurred, as an address a page can show. `None`
/// when the bytes are not a picture.
pub fn soft_cover(bytes: &[u8]) -> Option<String> {
    let cover = image::load_from_memory(bytes).ok()?.to_rgb8();
    let small = imageops::resize(&cover, SOFT_COVER_SIDE, SOFT_COVER_SIDE, FilterType::Triangle);
    let soft = imageops::blur(&small, BLUR);
    let mut png = Vec::new();
    soft.write_to(&mut Cursor::new(&mut png), ImageFormat::Png).ok()?;
    Some(data_url(&png))
}
