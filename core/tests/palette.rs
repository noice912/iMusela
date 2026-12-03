use app_core::palette::{from_artwork, vivid, Palette, Rgb, DEFAULT_PRIMARY, DEFAULT_SECONDARY};
use image::{codecs::jpeg::JpegEncoder, ImageBuffer, ImageEncoder, Rgb as ImgRgb, RgbImage};

fn png_of(img: &RgbImage) -> Vec<u8> {
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(img.as_raw(), img.width(), img.height(), image::ExtendedColorType::Rgb8)
        .unwrap();
    out
}

fn jpeg_of(img: &RgbImage) -> Vec<u8> {
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, 95)
        .write_image(img.as_raw(), img.width(), img.height(), image::ExtendedColorType::Rgb8)
        .unwrap();
    out
}

fn solid(w: u32, h: u32, c: [u8; 3]) -> RgbImage {
    ImageBuffer::from_pixel(w, h, ImgRgb(c))
}

fn hue(c: Rgb) -> f32 {
    let (r, g, b) = (c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    if d == 0.0 {
        return 0.0;
    }
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h * 60.0
}

fn hue_distance(a: f32, b: f32) -> f32 {
    let d = (a - b).abs() % 360.0;
    d.min(360.0 - d)
}

fn default_palette() -> Palette {
    Palette { primary: DEFAULT_PRIMARY, secondary: DEFAULT_SECONDARY }
}

#[test]
fn defaults_are_the_amber_pair() {
    assert_eq!(DEFAULT_PRIMARY, Rgb(0xFF, 0x8A, 0x1F));
    assert_eq!(DEFAULT_SECONDARY, Rgb(0xFF, 0xC4, 0x6B));
    assert_eq!(Palette::default(), default_palette());
}

#[test]
fn no_artwork_gives_default() {
    assert_eq!(from_artwork(None), default_palette());
}

#[test]
fn near_black_or_near_white_cover_gives_default() {
    let black = png_of(&solid(32, 32, [8, 8, 10]));
    let white = png_of(&solid(32, 32, [250, 250, 248]));
    assert_eq!(from_artwork(Some(&black)), default_palette());
    assert_eq!(from_artwork(Some(&white)), default_palette());
}

#[test]
fn grey_cover_gives_default() {
    let grey = png_of(&solid(32, 32, [128, 128, 128]));
    assert_eq!(from_artwork(Some(&grey)), default_palette());
}

#[test]
fn saturated_red_cover_gives_red_primary() {
    let red = png_of(&solid(32, 32, [255, 0, 0]));
    let p = from_artwork(Some(&red));
    assert!(hue_distance(hue(p.primary), 0.0) <= 20.0, "primary {:?}", p.primary);
}

#[test]
fn jpeg_cover_decodes_too() {
    let red = jpeg_of(&solid(32, 32, [255, 0, 0]));
    let p = from_artwork(Some(&red));
    assert_ne!(p, default_palette());
    assert!(hue_distance(hue(p.primary), 0.0) <= 20.0, "primary {:?}", p.primary);
}

#[test]
fn unreadable_bytes_give_default() {
    assert_eq!(from_artwork(Some(b"definitely not an image")), default_palette());
}

#[test]
fn empty_bytes_give_default() {
    assert_eq!(from_artwork(Some(&[])), default_palette());
}

#[test]
fn blue_and_red_cover_gives_distinct_hues() {
    let mut img = solid(32, 32, [0, 0, 255]);
    for y in 0..32 {
        for x in 16..32 {
            img.put_pixel(x, y, ImgRgb([255, 0, 0]));
        }
    }
    let p = from_artwork(Some(&png_of(&img)));
    assert!(
        hue_distance(hue(p.primary), hue(p.secondary)) >= 30.0,
        "{:?} vs {:?}",
        p.primary,
        p.secondary
    );
}

#[test]
fn single_hue_cover_gets_a_second_shade_of_the_same_hue() {
    let p = from_artwork(Some(&png_of(&solid(32, 32, [255, 0, 0]))));
    assert!(hue_distance(hue(p.primary), hue(p.secondary)) < 10.0);
    assert_ne!(p.primary, p.secondary);
}

fn lightness(c: Rgb) -> f32 {
    let (r, g, b) = (c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0);
    (r.max(g).max(b) + r.min(g).min(b)) / 2.0
}

#[test]
fn dark_cover_is_lifted_into_the_visible_range() {
    let p = from_artwork(Some(&png_of(&solid(32, 32, [80, 0, 0]))));
    assert!(hue_distance(hue(p.primary), 0.0) <= 20.0, "primary {:?}", p.primary);
    assert!(lightness(p.primary) >= 0.44, "primary {:?}", p.primary);
    assert!(lightness(p.primary) <= 0.71, "primary {:?}", p.primary);
}

#[test]
fn pale_single_hue_cover_still_gets_two_different_colours() {
    // Primary sits at the top of the lightness range, so the secondary has to go darker.
    let p = from_artwork(Some(&png_of(&solid(32, 32, [255, 180, 180]))));
    assert_ne!(p, default_palette());
    assert_ne!(p.primary, p.secondary);
    assert!(lightness(p.secondary) >= 0.44 && lightness(p.secondary) <= 0.71, "secondary {:?}", p.secondary);
}

#[test]
fn absurd_image_dimensions_give_default() {
    // A PNG header that claims 60000 x 60000 pixels with no real data behind it.
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    png.extend_from_slice(&[0, 0, 0, 13]);
    png.extend_from_slice(b"IHDR");
    png.extend_from_slice(&60000u32.to_be_bytes());
    png.extend_from_slice(&60000u32.to_be_bytes());
    png.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(from_artwork(Some(&png)), default_palette());
}

#[test]
fn a_colourful_frame_gives_its_colours() {
    let picked = vivid(&jpeg_of(&solid(64, 36, [30, 90, 230]))).expect("a vivid blue");
    assert!((hue(picked.primary) - 222.0).abs() < 12.0, "primary {:?}", picked.primary);
}

#[test]
fn a_grey_frame_gives_none_rather_than_the_default() {
    assert_eq!(vivid(&png_of(&solid(64, 36, [90, 90, 90]))), None);
    assert_eq!(vivid(b"not a picture"), None);
}
