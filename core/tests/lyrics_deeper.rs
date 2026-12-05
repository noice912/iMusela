//! The deeper search: names as YouTube and others give them, a looser match,
//! and plain lyrics when no time-stamped ones exist.

use app_core::lyrics::{choose, choose_loosely, cleaned, lines_of, spread, Candidate, Song};

fn song(title: &str, artist: &str, seconds: u64) -> Song {
    Song { title: title.into(), artist: artist.into(), album: "Album".into(), duration_ms: seconds * 1000 }
}

fn candidate(title: &str, artist: &str, seconds: f64, synced: Option<&str>, plain: Option<&str>) -> Candidate {
    Candidate {
        title: title.into(),
        artist: artist.into(),
        album: "Other".into(),
        duration_ms: (seconds * 1000.0) as u64,
        synced: synced.map(Into::into),
        plain: plain.map(Into::into),
    }
}

#[test]
fn a_channel_name_becomes_the_artist() {
    assert_eq!(cleaned(&song("Lavender Sunflower", "Tory Lanez - Topic", 200)).artist, "Tory Lanez");
    assert_eq!(cleaned(&song("Song", "RickAstleyVEVO", 200)).artist, "RickAstley");
}

#[test]
fn an_artist_named_in_the_title_moves_out_of_it() {
    let clean = cleaned(&song("Rick Astley - Never Gonna Give You Up (Official Video)", "RickAstleyVEVO", 213));
    assert_eq!(clean.title, "Never Gonna Give You Up (Official Video)");
    assert_eq!(clean.artist, "Rick Astley");
}

#[test]
fn a_title_with_a_dash_of_its_own_is_left_alone() {
    let clean = cleaned(&song("Intro - Live", "The Band", 200));
    assert_eq!(clean.title, "Intro - Live");
    assert_eq!(clean.artist, "The Band");
}

#[test]
fn the_loose_match_allows_eight_seconds_and_no_more() {
    let wanted = song("Blue Sky", "The Band", 200);
    assert!(choose_loosely(&wanted, &[candidate("Blue Sky", "The Band", 207.0, Some("[00:01.00]a"), None)]).is_some());
    assert!(choose_loosely(&wanted, &[candidate("Blue Sky", "The Band", 209.0, Some("[00:01.00]a"), None)]).is_none());
}

#[test]
fn the_loose_match_takes_plain_lyrics_but_prefers_time_stamped_ones() {
    let wanted = song("Blue Sky", "The Band", 200);
    let plain = candidate("Blue Sky", "The Band", 200.0, None, Some("a\nb"));
    let stamped = candidate("Blue Sky", "The Band", 205.0, Some("[00:01.00]a"), None);
    assert_eq!(choose_loosely(&wanted, std::slice::from_ref(&plain)), Some(&plain));
    assert_eq!(choose_loosely(&wanted, &[plain, stamped.clone()]), Some(&stamped));
}

#[test]
fn the_loose_match_still_turns_down_another_song() {
    let wanted = song("Blue Sky", "The Band", 200);
    assert!(choose_loosely(&wanted, &[candidate("Blue Skies", "The Band", 200.0, Some("[00:01.00]a"), None)]).is_none());
    assert!(choose_loosely(&wanted, &[candidate("Blue Sky", "Somebody Else", 200.0, Some("[00:01.00]a"), None)]).is_none());
    assert!(choose_loosely(&wanted, &[candidate("Blue Sky", "The Band", 200.0, None, None)]).is_none());
}

#[test]
fn the_strict_match_never_takes_plain_lyrics() {
    let wanted = song("Blue Sky", "The Band", 200);
    assert!(choose(&wanted, &[candidate("Blue Sky", "The Band", 200.0, None, Some("a"))]).is_none());
}

#[test]
fn plain_lyrics_are_spread_over_the_song_in_order() {
    let lines = spread("First line\n\nsecond\nthird and longest line", 200_000);
    let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(texts, ["First line", "second", "third and longest line"]);
    assert!(lines[0].at_ms >= 5_000, "a little in, past any intro: {}", lines[0].at_ms);
    assert!(lines.windows(2).all(|pair| pair[0].at_ms < pair[1].at_ms));
    assert!(lines.last().unwrap().at_ms < 190_000);
}

#[test]
fn nothing_to_spread_gives_no_lines() {
    assert!(spread(" \n\n", 200_000).is_empty());
}

#[test]
fn a_candidates_lines_are_its_time_stamped_ones_when_it_has_them() {
    let both = candidate("A", "B", 200.0, Some("[00:12.00]stamped"), Some("plain"));
    assert_eq!(lines_of(&both, 200_000)[0].at_ms, 12_000);
    let plain = candidate("A", "B", 200.0, None, Some("plain"));
    assert_eq!(lines_of(&plain, 200_000)[0].text, "plain");
}

#[test]
fn a_one_line_record_loses_to_a_full_one_even_when_closer_in_length() {
    let wanted = song("Blue Sky", "The Band", 213);
    let junk = candidate("Blue Sky", "The Band", 213.5, Some("[00:00.00]everything at once"), None);
    let full = candidate("Blue Sky", "The Band", 211.0, Some("[00:18.00]a\n[00:21.00]b\n[00:25.00]c\n[00:29.00]d"), None);
    assert_eq!(choose_loosely(&wanted, &[junk.clone(), full.clone()]), Some(&full));
    let strict = song("Blue Sky", "The Band", 212);
    assert_eq!(choose(&strict, &[junk.clone(), full.clone()]), Some(&full));
    // On its own, a short record is still better than nothing.
    assert_eq!(choose_loosely(&wanted, std::slice::from_ref(&junk)), Some(&junk));
}
