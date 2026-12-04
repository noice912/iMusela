use app_core::palette::Rgb;
use app_core::storyboard::{spec_in, Storyboard};
use image::{DynamicImage, ImageBuffer, Rgb as ImgRgb, RgbImage};

const SPEC: &str = "https://i.ytimg.com/sb/abcDEF12_-x/storyboard3_L$L/$N.jpg?sqp=-oaymwE|48#27#100#10#10#0#default#rs$AAA|80#45#120#10#10#2000#M$M#rs$BBB|160#90#120#5#5#2000#M$M#rs$CCC";

fn hue(c: Rgb) -> f32 {
    let (r, g, b) = (c.0 as f32, c.1 as f32, c.2 as f32);
    let max = r.max(g).max(b);
    let d = max - r.min(g).min(b);
    let h = if max == r { ((g - b) / d).rem_euclid(6.0) } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    h * 60.0
}

#[test]
fn the_spec_is_found_in_the_watch_page_and_unescaped() {
    let page = r#"..."playerStoryboardSpecRenderer":{"spec":"https://i.ytimg.com/sb/abcDEF12_-x/storyboard3_L$L/$N.jpg?sqp=a&rs=b|48#27#100#10#10#0#default#rs$AAA","recommendedLevel":1}..."#;
    assert_eq!(
        spec_in(page).as_deref(),
        Some("https://i.ytimg.com/sb/abcDEF12_-x/storyboard3_L$L/$N.jpg?sqp=a&rs=b|48#27#100#10#10#0#default#rs$AAA")
    );
    assert_eq!(spec_in("no storyboard here"), None);
}

#[test]
fn the_largest_frames_are_chosen_with_their_sheets() {
    let board = Storyboard::parse(SPEC).unwrap();
    assert_eq!((board.width, board.height, board.count, board.cols, board.rows, board.every_ms), (160, 90, 120, 5, 5, 2000));
    let urls = board.sheet_urls();
    assert_eq!(urls.len(), 5);
    assert_eq!(urls[0], "https://i.ytimg.com/sb/abcDEF12_-x/storyboard3_L2/M0.jpg?sqp=-oaymwE&sigh=rs$CCC");
    assert_eq!(urls[4], "https://i.ytimg.com/sb/abcDEF12_-x/storyboard3_L2/M4.jpg?sqp=-oaymwE&sigh=rs$CCC");
}

#[test]
fn with_only_the_first_level_its_frames_spread_over_the_video() {
    let board = Storyboard::parse(SPEC.split('|').take(2).collect::<Vec<_>>().join("|").as_str()).unwrap();
    assert_eq!(board.every_ms, 0);
    assert_eq!(
        board.sheet_urls(),
        vec!["https://i.ytimg.com/sb/abcDEF12_-x/storyboard3_L0/default.jpg?sqp=-oaymwE&sigh=rs$AAA"]
    );
}

#[test]
fn a_broken_spec_gives_none() {
    assert!(Storyboard::parse("https://i.ytimg.com/sb/x/$L/$N.jpg").is_none());
    assert!(Storyboard::parse("https://i.ytimg.com/sb/x/$L/$N.jpg|80#45#zero#10#10#2000#M$M#rs$B").is_none());
    assert!(Storyboard::parse("https://i.ytimg.com/sb/x/$L/$N.jpg|0#45#10#10#10#2000#M$M#rs$B").is_none());
}

#[test]
fn each_frame_on_a_sheet_gives_its_colours_in_order() {
    // Three across, two down; five frames: red, green, blue, grey, yellow.
    let tiles: [[u8; 3]; 5] = [[220, 30, 30], [30, 200, 60], [30, 60, 220], [110, 110, 110], [230, 210, 30]];
    let mut sheet: RgbImage = ImageBuffer::from_pixel(60, 20, ImgRgb([0, 0, 0]));
    for (at, colour) in tiles.iter().enumerate() {
        let (x0, y0) = ((at as u32 % 3) * 20, (at as u32 / 3) * 10);
        for y in y0..y0 + 10 {
            for x in x0..x0 + 20 {
                sheet.put_pixel(x, y, ImgRgb(*colour));
            }
        }
    }
    let board = Storyboard::parse("https://i.ytimg.com/sb/x/L$L/$N.jpg?a|20#10#5#3#2#1000#M$M#rs$S").unwrap();
    let colours = board.frames(&DynamicImage::ImageRgb8(sheet), 0);
    assert_eq!(colours.len(), 5);
    let hues: Vec<Option<f32>> = colours.iter().map(|c| c.map(|p| hue(p.primary))).collect();
    assert!(hues[0].unwrap() < 12.0 || hues[0].unwrap() > 348.0);
    assert!((hues[1].unwrap() - 133.0).abs() < 15.0);
    assert!((hues[2].unwrap() - 228.0).abs() < 15.0);
    assert_eq!(hues[3], None);
    assert!((hues[4].unwrap() - 54.0).abs() < 15.0);
}

#[test]
fn the_second_sheet_holds_only_what_is_left() {
    let board = Storyboard::parse("https://i.ytimg.com/sb/x/L$L/$N.jpg?a|20#10#8#3#2#1000#M$M#rs$S").unwrap();
    let sheet = DynamicImage::ImageRgb8(ImageBuffer::from_pixel(60, 20, ImgRgb([220, 30, 30])));
    assert_eq!(board.frames(&sheet, 1).len(), 2);
}

#[test]
fn only_youtube_s_own_picture_server_is_asked() {
    for base in [
        "http://i.ytimg.com/sb/x/L$L/$N.jpg?a",
        "https://evil.example/sb/x/L$L/$N.jpg?a",
        "https://i.ytimg.com.evil.example/sb/x/L$L/$N.jpg?a",
        "https://i.ytimg.com@evil.example/sb/x/L$L/$N.jpg?a",
    ] {
        assert!(Storyboard::parse(&format!("{base}|20#10#5#3#2#1000#M$M#rs$S")).is_none(), "{base}");
    }
    // Names and signatures only of the plain characters YouTube uses.
    assert!(Storyboard::parse("https://i.ytimg.com/sb/x/L$L/$N.jpg?a|20#10#5#3#2#1000#M$M/../x#rs$S").is_none());
    assert!(Storyboard::parse("https://i.ytimg.com/sb/x/L$L/$N.jpg?a|20#10#5#3#2#1000#M$M#rs$S&x=1").is_none());
}

#[test]
fn absurd_sizes_are_refused_rather_than_trusted() {
    let with = |fields: &str| Storyboard::parse(&format!("https://i.ytimg.com/sb/x/L$L/$N.jpg?a|{fields}#M$M#rs$S"));
    assert!(with("20#10#5#3#2#1000").is_some());
    assert!(with("5000#10#5#3#2#1000").is_none());
    assert!(with("20#10#5#4294967295#4294967295#1000").is_none());
    assert!(with("20#10#4294967295#3#2#1000").is_none());
}
