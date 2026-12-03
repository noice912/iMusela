use app_core::displays::Display;
use app_core::settings::Settings;
use app_core::wallpaper::{soft_cover, wallpaper_displays, SOFT_COVER_SIDE};

fn on() -> Settings {
    Settings { wallpaper_on: true, ..Settings::default() }
}

fn display(id: &str) -> Display {
    Display { id: id.into(), x: 0, y: 0, width: 3840, height: 2160, scale: 1.5 }
}

#[test]
fn every_showing_display_gets_the_wallpaper_while_music_is_on() {
    let showing = vec![display("one"), display("two")];
    let wanted = wallpaper_displays(&showing, &on(), true, true);
    assert_eq!(wanted, showing);
}

#[test]
fn the_lights_display_switches_do_not_take_the_wallpaper_away() {
    let settings = Settings { displays_off: vec!["two".into()], ..on() };
    let wanted = wallpaper_displays(&[display("one"), display("two")], &settings, true, true);
    assert_eq!(wanted.len(), 2);
}

#[test]
fn no_wallpaper_when_switched_off_without_a_cover_or_after_the_music_stopped() {
    let showing = vec![display("one")];
    // Off until asked for.
    assert!(wallpaper_displays(&showing, &Settings::default(), true, true).is_empty());
    assert!(wallpaper_displays(&showing, &on(), false, true).is_empty());
    assert!(wallpaper_displays(&showing, &on(), true, false).is_empty());
    // A display with something full screen in front is not in `showing` at all.
    assert!(wallpaper_displays(&[], &on(), true, true).is_empty());
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let picture = image::RgbImage::from_fn(width, height, |x, _| {
        if x < width / 2 {
            image::Rgb([200, 40, 40])
        } else {
            image::Rgb([40, 40, 200])
        }
    });
    let mut bytes = Vec::new();
    picture.write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png).unwrap();
    bytes
}

#[test]
fn the_soft_cover_is_a_tiny_blurred_picture_of_the_cover() {
    let url = soft_cover(&png(600, 600)).expect("a picture");
    assert!(url.starts_with("data:image/png;base64,"));
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(url.trim_start_matches("data:image/png;base64,"))
        .unwrap();
    let small = image::load_from_memory(&bytes).unwrap().to_rgb8();
    assert_eq!(small.dimensions(), (SOFT_COVER_SIDE, SOFT_COVER_SIDE));
    // The sharp edge in the middle is softened into a blend.
    let middle = small.get_pixel(SOFT_COVER_SIDE / 2, SOFT_COVER_SIDE / 2);
    assert!(middle[0] > 60 && middle[0] < 190, "{middle:?}");
    // It stays small, whatever the size of the cover.
    assert!(url.len() < 8_000, "{}", url.len());
}

#[test]
fn a_cover_that_is_not_a_picture_gives_none() {
    assert_eq!(soft_cover(b"not a picture"), None);
    assert_eq!(soft_cover(&[]), None);
}
