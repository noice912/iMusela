use app_core::video::{search_words, video_ids, Video};

#[test]
fn the_ids_come_in_page_order_each_once() {
    let page = r#"x"videoId":"dQw4w9WgXcQ",y"videoId":"dQw4w9WgXcQ" z "videoId":"abcDEF12_-x" "videoId":"third333333""#;
    assert_eq!(video_ids(page, 5), vec!["dQw4w9WgXcQ", "abcDEF12_-x", "third333333"]);
}

#[test]
fn only_as_many_as_asked_for() {
    let page = r#""videoId":"aaaaaaaaaaa" "videoId":"bbbbbbbbbbb" "videoId":"ccccccccccc""#;
    assert_eq!(video_ids(page, 2), vec!["aaaaaaaaaaa", "bbbbbbbbbbb"]);
}

#[test]
fn a_malformed_id_is_skipped() {
    // Too short, a stray quote inside, and one cut off at the end of the page.
    let page = r#""videoId":"short" "videoId":"bad"id12345" "videoId":"good_id-123" "videoId":"cutof"#;
    assert_eq!(video_ids(page, 5), vec!["good_id-123"]);
}

#[test]
fn a_page_without_videos_gives_none() {
    assert!(video_ids("<html>consent</html>", 3).is_empty());
}

#[test]
fn the_search_names_the_artist_the_song_and_asks_for_the_video() {
    assert_eq!(search_words("Never Gonna Give You Up", "Rick Astley"), "Rick Astley Never Gonna Give You Up official video");
    assert_eq!(search_words("Intro", ""), "Intro official video");
}

use app_core::video::picture_shape;
use image::{Rgb, RgbImage};

/// A 480 x 360 thumbnail, black but for a lit box.
fn thumbnail(left: u32, top: u32, right: u32, bottom: u32) -> RgbImage {
    RgbImage::from_fn(480, 360, |x, y| {
        if (left..right).contains(&x) && (top..bottom).contains(&y) {
            // Not flat: a picture has dark patches too.
            if (x / 7 + y / 5) % 9 == 0 { Rgb([4, 4, 4]) } else { Rgb([120, 90, 60]) }
        } else {
            Rgb([2, 2, 3])
        }
    })
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.03
}

#[test]
fn a_wide_video_is_wide() {
    // A 16:9 video in YouTube's 4:3 thumbnail: bars above and below.
    let shape = picture_shape(&thumbnail(0, 45, 480, 315));
    assert!(near(shape, 16.0 / 9.0), "{shape}");
}

#[test]
fn a_square_old_video_inside_a_wide_one_is_four_by_three() {
    // A 4:3 picture with its own bars inside a 16:9 frame, in the 4:3 thumbnail.
    let shape = picture_shape(&thumbnail(60, 45, 420, 315));
    assert!(near(shape, 4.0 / 3.0), "{shape}");
}

#[test]
fn a_four_by_three_video_fills_the_thumbnail() {
    let shape = picture_shape(&thumbnail(0, 0, 480, 360));
    assert!(near(shape, 4.0 / 3.0), "{shape}");
}

#[test]
fn a_dark_thumbnail_counts_as_wide() {
    let shape = picture_shape(&thumbnail(0, 0, 0, 0));
    assert!(near(shape, 16.0 / 9.0), "{shape}");
}

#[test]
fn of_three_frames_the_middle_shape_wins_so_one_dark_scene_cannot_mislead() {
    use app_core::video::middle_shape;
    assert!(near(middle_shape(vec![1.28, 2.1, 1.29]), 1.29));
    assert!(near(middle_shape(vec![1.33]), 1.33));
    assert!(near(middle_shape(vec![]), 16.0 / 9.0));
}

#[test]
fn a_tall_video_is_measured_tall_so_it_is_enlarged_enough_to_fill_the_screen() {
    // A portrait picture (a third as wide as tall) in the middle of the
    // thumbnail: as narrow as the measure goes.
    let shape = picture_shape(&thumbnail(180, 0, 300, 360));
    assert!(near(shape, 0.5), "{shape}");
}

#[test]
fn a_video_kept_before_colours_were_read_has_none() {
    let old: Video = serde_json::from_str(r#"{"id":"dQw4w9WgXcQ","shape":1.78}"#).unwrap();
    assert!(old.colours.is_empty());
}
