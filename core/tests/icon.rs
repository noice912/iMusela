//! The icon by the clock: the cover as a disc with a ring around it that
//! thickens on the beat.

use std::io::Cursor;

use app_core::audio::BeatFrame;
use app_core::icon::{fit_tooltip, tooltip, IconArt, IconBeat, ICON_SIZE, RING_STEPS, TOOLTIP_CHARS, TOOLTIP_UNITS};
use app_core::palette::{Palette, Rgb};
use image::{ImageFormat, Rgb as Pixel, RgbImage};

const TOP: u8 = RING_STEPS - 1;

fn palette() -> Palette {
    Palette { primary: Rgb(255, 138, 31), secondary: Rgb(20, 60, 220) }
}

fn png(image: &RgbImage) -> Vec<u8> {
    let mut bytes = Vec::new();
    image.write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png).unwrap();
    bytes
}

fn red_cover() -> Vec<u8> {
    png(&RgbImage::from_pixel(64, 64, Pixel([200, 30, 40])))
}

fn pixel(frame: &[u8], x: u32, y: u32) -> [u8; 4] {
    let at = ((y * ICON_SIZE + x) * 4) as usize;
    [frame[at], frame[at + 1], frame[at + 2], frame[at + 3]]
}

/// How much of the picture is drawn at all: the sum of every pixel's opacity.
fn ink(frame: &[u8]) -> u32 {
    frame.chunks(4).map(|pixel| pixel[3] as u32).sum()
}

fn quiet() -> BeatFrame {
    BeatFrame { level: 0.5, onset: false }
}

fn beat() -> BeatFrame {
    BeatFrame { level: 0.9, onset: true }
}

#[test]
fn a_frame_is_32_by_32_pixels_of_red_green_blue_and_opacity() {
    assert_eq!(ICON_SIZE, 32);
    assert_eq!(RING_STEPS, 8);
    let art = IconArt::new(Some(&red_cover()), palette());
    assert_eq!(art.frame(0).len(), 32 * 32 * 4);
    assert_eq!(art.frame(TOP).len(), 32 * 32 * 4);
}

#[test]
fn the_corners_are_see_through_at_every_step() {
    let art = IconArt::new(Some(&red_cover()), palette());
    for step in 0..RING_STEPS {
        let frame = art.frame(step);
        for (x, y) in [(0, 0), (31, 0), (0, 31), (31, 31)] {
            assert_eq!(pixel(&frame, x, y)[3], 0, "corner {x},{y} at step {step}");
        }
    }
}

#[test]
fn the_middle_is_the_cover() {
    let frame = IconArt::new(Some(&red_cover()), palette()).frame(0);
    assert_eq!(pixel(&frame, 16, 16), [200, 30, 40, 255]);
    assert_eq!(pixel(&frame, 8, 16), [200, 30, 40, 255]);
}

#[test]
fn the_ring_is_the_palettes_first_colour() {
    let frame = IconArt::new(Some(&red_cover()), palette()).frame(0);
    // Straight above the middle, 12.5 pixels out.
    let [r, g, b, opacity] = pixel(&frame, 15, 3);
    assert_eq!([r, g, b], [255, 138, 31]);
    assert!(opacity > 128, "ring opacity {opacity}");
}

#[test]
fn the_ring_grows_with_every_step() {
    let art = IconArt::new(Some(&red_cover()), palette());
    for step in 1..RING_STEPS {
        assert_ne!(art.frame(step), art.frame(step - 1), "step {step}");
        assert!(ink(&art.frame(step)) > ink(&art.frame(step - 1)), "step {step}");
    }
    // The cover itself does not change.
    assert_eq!(pixel(&art.frame(TOP), 16, 16), pixel(&art.frame(0), 16, 16));
}

#[test]
fn a_step_past_the_top_is_the_top() {
    let art = IconArt::new(Some(&red_cover()), palette());
    assert_eq!(art.frame(200), art.frame(TOP));
}

#[test]
fn without_a_cover_the_middle_is_the_palettes_second_colour() {
    let frame = IconArt::new(None, palette()).frame(0);
    assert_eq!(pixel(&frame, 16, 16), [20, 60, 220, 255]);
    assert_eq!(pixel(&frame, 15, 3)[..3], [255, 138, 31]);
}

#[test]
fn bytes_that_are_not_a_picture_count_as_no_cover() {
    let broken = IconArt::new(Some(b"not a picture at all"), palette());
    let none = IconArt::new(None, palette());
    assert_eq!(broken.frame(3), none.frame(3));
    assert_eq!(IconArt::new(Some(&[]), palette()).frame(0), none.frame(0));
}

#[test]
fn a_wide_cover_is_cut_from_its_middle_not_squashed() {
    // Green at both ends, red in the middle half.
    let mut wide = RgbImage::from_pixel(128, 64, Pixel([0, 200, 0]));
    for x in 32..96 {
        for y in 0..64 {
            wide.put_pixel(x, y, Pixel([200, 30, 40]));
        }
    }
    let frame = IconArt::new(Some(&png(&wide)), palette()).frame(0);
    assert_eq!(pixel(&frame, 7, 16), [200, 30, 40, 255]);
    assert_eq!(pixel(&frame, 24, 16), [200, 30, 40, 255]);
}

// The ring's beat. Frames come 60 times a second.

#[test]
fn nothing_needs_drawing_until_a_beat_lands() {
    let mut ring = IconBeat::new();
    for _ in 0..120 {
        assert_eq!(ring.push(quiet()), None);
    }
}

#[test]
fn a_beat_jumps_to_the_top_step() {
    let mut ring = IconBeat::new();
    assert_eq!(ring.push(beat()), Some(TOP));
}

#[test]
fn the_ring_is_back_at_rest_within_a_quarter_of_a_second() {
    let mut ring = IconBeat::new();
    let mut steps = vec![ring.push(beat())];
    // 15 frames are 250 ms.
    for _ in 0..15 {
        steps.push(ring.push(quiet()));
    }
    let drawn: Vec<u8> = steps.into_iter().flatten().collect();
    assert_eq!(drawn.first(), Some(&TOP));
    assert_eq!(drawn.last(), Some(&0));
    assert!(drawn.windows(2).all(|pair| pair[1] < pair[0]), "steps only fall: {drawn:?}");
    // And then it stays there without asking for more drawing.
    for _ in 0..60 {
        assert_eq!(ring.push(quiet()), None);
    }
}

#[test]
fn it_never_asks_for_more_than_15_drawings_a_second() {
    // A beat on every single frame is the worst case.
    let mut ring = IconBeat::new();
    let mut gap = 4;
    let mut drawings = 0;
    for frame in 0..600 {
        let heard = if frame % 3 == 0 { beat() } else { quiet() };
        if ring.push(heard).is_some() {
            assert!(gap >= 4, "two drawings {gap} frames apart at frame {frame}");
            gap = 0;
            drawings += 1;
        }
        gap += 1;
    }
    assert!(drawings <= 150, "{drawings} drawings in ten seconds");
    assert!(drawings > 0);
}

#[test]
fn a_second_beat_during_the_fall_lifts_the_ring_again() {
    let mut ring = IconBeat::new();
    ring.push(beat());
    let mut before = Vec::new();
    for _ in 0..6 {
        before.extend(ring.push(quiet()));
    }
    let lowest = *before.last().unwrap();
    let mut after = Vec::new();
    after.extend(ring.push(beat()));
    for _ in 0..4 {
        after.extend(ring.push(quiet()));
    }
    assert!(after.first().is_some_and(|step| *step > lowest), "before {before:?}, after {after:?}");
}

#[test]
fn the_same_step_is_never_asked_for_twice_in_a_row() {
    let mut ring = IconBeat::new();
    let mut last = None;
    for frame in 0..600 {
        let heard = if frame % 30 == 0 { beat() } else { quiet() };
        if let Some(step) = ring.push(heard) {
            assert_ne!(Some(step), last, "frame {frame}");
            last = Some(step);
        }
    }
}

// ---- The tooltip ----

fn plain(name: &str) -> String {
    name.to_string()
}

#[test]
fn the_tooltip_names_the_song_and_says_when_it_is_paused() {
    assert_eq!(tooltip("Levitating", "Dua Lipa", true, plain).as_deref(), Some("Levitating - Dua Lipa"));
    assert_eq!(tooltip("Levitating", "Dua Lipa", false, plain).as_deref(), Some("Levitating - Dua Lipa\nPaused"));
    assert_eq!(tooltip("Levitating", "", true, plain).as_deref(), Some("Levitating"));
    assert_eq!(tooltip("", "Dua Lipa", true, plain), None);
}

#[test]
fn the_tooltip_cuts_a_long_name_but_keeps_paused_whole() {
    let long = "a".repeat(300);
    let said = tooltip(&long, "", false, plain).unwrap();
    let (name, rest) = said.split_once('\n').unwrap();
    assert_eq!(name.chars().count(), TOOLTIP_CHARS);
    assert_eq!(rest, "Paused");
}

fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

#[test]
fn a_short_tooltip_is_left_as_it_is() {
    assert_eq!(fit_tooltip("Levitating - Dua Lipa\nPaused", None), "Levitating - Dua Lipa\nPaused");
    assert_eq!(fit_tooltip("iMusela", Some("Sleep timer on")), "iMusela\nSleep timer on");
}

#[test]
fn the_lines_under_a_long_name_are_kept_whole_within_what_windows_shows() {
    // 100 letters, "Paused" and the sleep timer's line come to more than
    // Windows keeps: the name gives way.
    let said = tooltip(&"a".repeat(300), "", false, plain).unwrap();
    let fitted = fit_tooltip(&said, Some("Pausing after this song"));
    assert!(units(&fitted) <= TOOLTIP_UNITS, "{} units", units(&fitted));
    assert!(fitted.ends_with("a\nPaused\nPausing after this song"), "{fitted}");
}

#[test]
fn a_name_of_emojis_is_measured_as_windows_measures_it() {
    // Each of these takes two of Windows' units.
    let said = tooltip(&"🎵".repeat(300), "", false, plain).unwrap();
    let fitted = fit_tooltip(&said, Some("Sleep timer on"));
    assert!(units(&fitted) <= TOOLTIP_UNITS, "{} units", units(&fitted));
    let (name, rest) = fitted.split_once('\n').unwrap();
    assert!(name.chars().all(|c| c == '🎵') && !name.is_empty());
    assert_eq!(rest, "Paused\nSleep timer on");
}

#[test]
fn a_tooltip_never_passes_what_windows_shows() {
    let fitted = fit_tooltip("a", Some(&"b".repeat(300)));
    assert_eq!(units(&fitted), TOOLTIP_UNITS);
}

#[test]
fn the_tooltip_shows_the_name_as_safe_mode_does() {
    let masked = tooltip("Song", "Band", true, |name| name.replace("Song", "S***")).unwrap();
    assert_eq!(masked, "S*** - Band");
}
