use app_core::media::{Session, SourceApp, Track};
use app_core::palette::{from_artwork, Palette, PaletteFollower};
use image::{ImageBuffer, ImageEncoder, Rgb as ImgRgb, RgbImage};

fn cover(colour: [u8; 3]) -> Vec<u8> {
    let img: RgbImage = ImageBuffer::from_pixel(32, 32, ImgRgb(colour));
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(img.as_raw(), 32, 32, image::ExtendedColorType::Rgb8)
        .unwrap();
    out
}

fn session(id: &str, title: &str, artwork: Option<Vec<u8>>) -> Session {
    Session {
        id: id.to_string(),
        app: SourceApp::Other(id.to_string()),
        track: Some(Track {
            title: title.to_string(),
            artist: String::new(),
            album: String::new(),
            duration_ms: None,
            artwork,
        }),
        playing: true,
        position_ms: 0,
        position_stamp_ms: None,
    }
}

const BLUE: [u8; 3] = [20, 60, 220];
const GREEN: [u8; 3] = [30, 200, 60];

#[test]
fn starts_with_the_default_colours() {
    assert_eq!(PaletteFollower::new().palette(), Palette::default());
}

#[test]
fn a_cover_gives_its_colours() {
    let mut follower = PaletteFollower::new();
    let blue = cover(BLUE);
    let changed = follower.follow(Some(&session("a", "one", Some(blue.clone()))));
    assert_eq!(changed, Some(from_artwork(Some(&blue))));
    assert_eq!(follower.palette(), from_artwork(Some(&blue)));
}

#[test]
fn the_same_cover_again_is_not_a_change() {
    let mut follower = PaletteFollower::new();
    let playing = session("a", "one", Some(cover(BLUE)));
    follower.follow(Some(&playing));
    assert_eq!(follower.follow(Some(&playing)), None);
}

#[test]
fn a_new_cover_under_the_same_title_is_a_change() {
    // The system can report the next song's title before its cover.
    let mut follower = PaletteFollower::new();
    follower.follow(Some(&session("a", "two", Some(cover(BLUE)))));
    let green = cover(GREEN);
    let changed = follower.follow(Some(&session("a", "two", Some(green.clone()))));
    assert_eq!(changed, Some(from_artwork(Some(&green))));
}

#[test]
fn a_cover_that_goes_missing_keeps_the_colours() {
    let mut follower = PaletteFollower::new();
    let blue = cover(BLUE);
    follower.follow(Some(&session("a", "one", Some(blue.clone()))));
    assert_eq!(follower.follow(Some(&session("a", "two", None))), None);
    assert_eq!(follower.palette(), from_artwork(Some(&blue)));
}

#[test]
fn another_source_without_a_cover_goes_back_to_the_default() {
    let mut follower = PaletteFollower::new();
    follower.follow(Some(&session("a", "one", Some(cover(BLUE)))));
    assert_eq!(follower.follow(Some(&session("b", "one", None))), Some(Palette::default()));
    assert_eq!(follower.palette(), Palette::default());
}

#[test]
fn nothing_followed_keeps_the_colours() {
    let mut follower = PaletteFollower::new();
    let blue = cover(BLUE);
    follower.follow(Some(&session("a", "one", Some(blue.clone()))));
    assert_eq!(follower.follow(None), None);
    assert_eq!(follower.palette(), from_artwork(Some(&blue)));
}

#[test]
fn the_same_cover_coming_back_after_a_gap_is_not_a_change() {
    let mut follower = PaletteFollower::new();
    let playing = session("a", "one", Some(cover(BLUE)));
    follower.follow(Some(&playing));
    follower.follow(Some(&session("a", "one", None)));
    assert_eq!(follower.follow(Some(&playing)), None);
}
