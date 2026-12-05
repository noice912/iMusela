//! Nudging lyrics that run early or late.

use app_core::lyrics::{nudged, shifted, song_key, Line, Song, MAX_NUDGE_MS};

fn line(at_ms: u64, text: &str) -> Line {
    Line { at_ms, text: text.to_string() }
}

#[test]
fn a_nudge_moves_every_line_later_or_earlier() {
    let lines = [line(0, ""), line(1_000, "one"), line(5_500, "two")];
    assert_eq!(shifted(&lines, 500), [line(500, ""), line(1_500, "one"), line(6_000, "two")]);
    assert_eq!(shifted(&lines, -750), [line(0, ""), line(250, "one"), line(4_750, "two")]);
    assert_eq!(shifted(&lines, 0), lines);
}

#[test]
fn no_line_starts_before_the_song() {
    let lines = [line(300, "early")];
    assert_eq!(shifted(&lines, -2_000), [line(0, "early")]);
}

#[test]
fn nudges_add_up_but_stop_at_ten_seconds() {
    assert_eq!(nudged(0, 250), 250);
    assert_eq!(nudged(250, -500), -250);
    assert_eq!(nudged(9_900, 250), MAX_NUDGE_MS);
    assert_eq!(nudged(-9_900, -250), -MAX_NUDGE_MS);
    assert_eq!(nudged(i64::MAX, 250), MAX_NUDGE_MS);
}

#[test]
fn a_song_is_remembered_by_its_name_and_length_not_their_case() {
    let song = Song {
        title: "Blinding Lights".into(),
        artist: "The Weeknd".into(),
        album: "After Hours".into(),
        duration_ms: 200_040,
    };
    assert_eq!(song_key(&song), "blinding lights|the weeknd|after hours|200");
    let louder = Song { title: "BLINDING LIGHTS".into(), ..song.clone() };
    assert_eq!(song_key(&louder), song_key(&song));
}
