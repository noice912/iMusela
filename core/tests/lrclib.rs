//! Reading what LRCLIB answers, and what it is asked.

use app_core::lyrics::lrclib::{candidates_from_json, search_terms};
use app_core::lyrics::{Candidate, Song};

const ONE: &str = r#"{"id":1,"trackName":"Blue Sky","artistName":"The Band","albumName":"An Album",
  "duration":233,"instrumental":false,"plainLyrics":"Words","syncedLyrics":"[00:17.12] Words"}"#;

#[test]
fn one_record_is_one_candidate() {
    assert_eq!(candidates_from_json(ONE), vec![Candidate {
        title: "Blue Sky".into(),
        artist: "The Band".into(),
        album: "An Album".into(),
        duration_ms: 233_000,
        synced: Some("[00:17.12] Words".into()),
        plain: Some("Words".into()),
    }]);
}

#[test]
fn a_list_of_records_is_a_list_of_candidates() {
    let list = format!(
        r#"[{ONE},{{"id":2,"trackName":"Blue Sky (Live)","artistName":"The Band","albumName":null,"duration":301.5,"syncedLyrics":null}}]"#
    );
    let found = candidates_from_json(&list);
    assert_eq!(found.len(), 2);
    assert_eq!(found[1].title, "Blue Sky (Live)");
    assert_eq!(found[1].album, "");
    assert_eq!(found[1].duration_ms, 301_500);
    assert_eq!(found[1].synced, None);
}

#[test]
fn a_record_without_timed_lyrics_has_none() {
    let record = r#"{"trackName":"Blue Sky","artistName":"The Band","duration":233,"instrumental":true}"#;
    assert_eq!(candidates_from_json(record)[0].synced, None);
}

#[test]
fn a_not_found_answer_is_no_candidates() {
    let not_found = r#"{"code":404,"name":"TrackNotFound","message":"Failed to find specified track"}"#;
    assert!(candidates_from_json(not_found).is_empty());
}

#[test]
fn rubbish_is_no_candidates() {
    assert!(candidates_from_json("").is_empty());
    assert!(candidates_from_json("<html>busy</html>").is_empty());
    assert!(candidates_from_json("[1, 2, \"three\"]").is_empty());
    assert!(candidates_from_json("[]").is_empty());
}

#[test]
fn a_search_asks_for_the_bare_title_and_the_first_artist() {
    let song = Song {
        title: "Blue Sky (feat. A Guest) - Remastered 2011".into(),
        artist: "The Band, A Guest".into(),
        album: "An Album".into(),
        duration_ms: 233_000,
    };
    assert_eq!(search_terms(&song), ("Blue Sky".to_string(), "The Band".to_string()));
}

#[test]
fn a_search_keeps_a_title_that_is_only_brackets() {
    let song = Song { title: "(Untitled)".into(), artist: "The Band".into(), album: String::new(), duration_ms: 1 };
    assert_eq!(search_terms(&song).0, "(Untitled)");
}
