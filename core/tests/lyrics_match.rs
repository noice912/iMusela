//! Choosing the right lyrics: the wrong song's words are worse than none.

use app_core::lyrics::{choose, Candidate, Song};
use app_core::media::Track;

const WORDS: &str = "[00:10.00]Words";

fn song(title: &str, artist: &str, seconds: u64) -> Song {
    Song { title: title.into(), artist: artist.into(), album: "Album".into(), duration_ms: seconds * 1000 }
}

fn candidate(title: &str, artist: &str, seconds: f64) -> Candidate {
    Candidate {
        title: title.into(),
        artist: artist.into(),
        album: "Album".into(),
        duration_ms: (seconds * 1000.0) as u64,
        synced: Some(WORDS.into()),
        plain: None,
    }
}

fn track(title: &str, duration_ms: Option<u64>) -> Track {
    Track { title: title.into(), artist: "Artist".into(), album: "Album".into(), duration_ms, artwork: None }
}

#[test]
fn the_same_song_at_the_same_length_is_chosen() {
    let found = [candidate("Blue Sky", "The Band", 200.0)];
    assert_eq!(choose(&song("Blue Sky", "The Band", 200), &found), Some(&found[0]));
}

#[test]
fn up_to_two_seconds_of_difference_is_accepted_and_no_more() {
    let wanted = song("Blue Sky", "The Band", 200);
    assert!(choose(&wanted, &[candidate("Blue Sky", "The Band", 202.0)]).is_some());
    assert!(choose(&wanted, &[candidate("Blue Sky", "The Band", 198.0)]).is_some());
    assert!(choose(&wanted, &[candidate("Blue Sky", "The Band", 202.6)]).is_none());
    assert!(choose(&wanted, &[candidate("Blue Sky", "The Band", 197.0)]).is_none());
}

#[test]
fn a_live_version_of_another_length_is_not_chosen() {
    let found = [candidate("Blue Sky", "The Band", 312.0)];
    assert_eq!(choose(&song("Blue Sky", "The Band", 200), &found), None);
}

#[test]
fn another_artists_song_of_the_same_name_and_length_is_not_chosen() {
    let found = [candidate("Blue Sky", "Somebody Else", 200.0)];
    assert_eq!(choose(&song("Blue Sky", "The Band", 200), &found), None);
}

#[test]
fn another_title_is_not_chosen() {
    let found = [candidate("Blue Skies", "The Band", 200.0)];
    assert_eq!(choose(&song("Blue Sky", "The Band", 200), &found), None);
}

#[test]
fn capitals_and_punctuation_do_not_matter() {
    let found = [candidate("DON'T STOP (me now)!", "the band", 200.0)];
    assert!(choose(&song("Don’t Stop", "The Band", 200), &found).is_some());
}

#[test]
fn extras_after_the_title_do_not_matter() {
    let wanted = song("Blue Sky - Remastered 2011", "The Band", 200);
    assert!(choose(&wanted, &[candidate("Blue Sky", "The Band", 200.0)]).is_some());
    let wanted = song("Blue Sky (feat. Someone)", "The Band", 200);
    assert!(choose(&wanted, &[candidate("Blue Sky", "The Band", 200.0)]).is_some());
    let wanted = song("Blue Sky", "The Band", 200);
    assert!(choose(&wanted, &[candidate("Blue Sky [Deluxe Edition]", "The Band", 200.0)]).is_some());
    assert!(choose(&wanted, &[candidate("Blue Sky feat. Someone", "The Band", 200.0)]).is_some());
}

#[test]
fn a_title_that_is_only_brackets_is_compared_as_it_is() {
    let found = [candidate("(Untitled)", "The Band", 200.0)];
    assert!(choose(&song("(Untitled)", "The Band", 200), &found).is_some());
    assert!(choose(&song("Something", "The Band", 200), &found).is_none());
}

#[test]
fn one_of_several_artists_is_enough() {
    let wanted = song("Blue Sky", "The Band, A Guest", 200);
    assert!(choose(&wanted, &[candidate("Blue Sky", "The Band", 200.0)]).is_some());
    let wanted = song("Blue Sky", "The Band", 200);
    assert!(choose(&wanted, &[candidate("Blue Sky", "The Band & A Guest", 200.0)]).is_some());
    assert!(choose(&wanted, &[candidate("Blue Sky", "The Band feat. A Guest", 200.0)]).is_some());
}

#[test]
fn part_of_a_name_is_not_one_of_several_artists() {
    let wanted = song("Blue Sky", "Band", 200);
    assert!(choose(&wanted, &[candidate("Blue Sky", "The Bandits", 200.0)]).is_none());
}

#[test]
fn words_without_times_are_no_use() {
    let mut plain = candidate("Blue Sky", "The Band", 200.0);
    plain.synced = None;
    assert_eq!(choose(&song("Blue Sky", "The Band", 200), &[plain]), None);
    let mut empty = candidate("Blue Sky", "The Band", 200.0);
    empty.synced = Some("   ".into());
    assert_eq!(choose(&song("Blue Sky", "The Band", 200), &[empty]), None);
}

#[test]
fn the_closest_length_wins() {
    let found = [
        candidate("Blue Sky", "The Band", 201.8),
        candidate("Blue Sky", "The Band", 200.2),
        candidate("Blue Sky", "The Band", 198.5),
    ];
    assert_eq!(choose(&song("Blue Sky", "The Band", 200), &found), Some(&found[1]));
}

#[test]
fn the_same_album_wins_over_a_closer_length() {
    // The same song is often on a single, an album and a collection, each
    // timed a little differently.
    let mut other_album = candidate("Blue Sky", "The Band", 200.0);
    other_album.album = "Greatest Hits".into();
    let found = [other_album, candidate("Blue Sky", "The Band", 201.0)];
    assert_eq!(choose(&song("Blue Sky", "The Band", 200), &found), Some(&found[1]));
}

#[test]
fn nothing_found_is_nothing_chosen() {
    assert_eq!(choose(&song("Blue Sky", "The Band", 200), &[]), None);
}

#[test]
fn a_track_becomes_a_song_only_with_a_title_and_a_length() {
    assert_eq!(
        Song::from_track(&track("Blue Sky", Some(200_000))),
        Some(Song { title: "Blue Sky".into(), artist: "Artist".into(), album: "Album".into(), duration_ms: 200_000 })
    );
    assert_eq!(Song::from_track(&track("", Some(200_000))), None);
    assert_eq!(Song::from_track(&track("   ", Some(200_000))), None);
    assert_eq!(Song::from_track(&track("Blue Sky", None)), None);
    assert_eq!(Song::from_track(&track("Blue Sky", Some(0))), None);
}
