use app_core::lyrics::shelf::{Shelf, Want};
use app_core::lyrics::{Line, Song};

fn song(title: &str) -> Song {
    Song { title: title.into(), artist: "Artist".into(), album: "Album".into(), duration_ms: 200_000 }
}

fn lines(words: &[&str]) -> Vec<Line> {
    words.iter().enumerate().map(|(i, w)| Line { at_ms: i as u64 * 1000, text: w.to_string() }).collect()
}

fn ticket(want: Want) -> u64 {
    match want {
        Want::Ask(ticket) => ticket,
        other => panic!("expected to be told to ask, got {other:?}"),
    }
}

#[test]
fn a_new_song_must_be_asked_about() {
    let mut shelf = Shelf::new();
    assert!(matches!(shelf.want(Some(song("One"))), Want::Ask(_)));
    assert!(shelf.waiting());
    assert!(shelf.lines().is_empty());
}

#[test]
fn the_same_song_is_asked_about_only_once() {
    let mut shelf = Shelf::new();
    let first = ticket(shelf.want(Some(song("One"))));
    assert_eq!(shelf.want(Some(song("One"))), Want::Same);
    assert!(shelf.answer(first, lines(&["a", "b"])));
    assert_eq!(shelf.want(Some(song("One"))), Want::Same);
}

#[test]
fn an_answer_is_kept_for_the_song_it_was_asked_for() {
    let mut shelf = Shelf::new();
    let first = ticket(shelf.want(Some(song("One"))));
    assert!(shelf.still_wanted(first));
    assert!(shelf.answer(first, lines(&["a", "b"])));
    assert_eq!(shelf.lines(), lines(&["a", "b"]).as_slice());
    assert!(!shelf.waiting());
}

#[test]
fn an_answer_that_arrives_after_the_song_changed_is_dropped() {
    let mut shelf = Shelf::new();
    let first = ticket(shelf.want(Some(song("One"))));
    let second = ticket(shelf.want(Some(song("Two"))));
    assert_ne!(first, second);
    assert!(!shelf.still_wanted(first));
    assert!(!shelf.answer(first, lines(&["wrong"])));
    assert!(shelf.lines().is_empty());
    assert!(shelf.waiting());
    assert!(shelf.answer(second, lines(&["right"])));
    assert_eq!(shelf.lines(), lines(&["right"]).as_slice());
}

#[test]
fn a_new_song_takes_the_old_lines_away_at_once() {
    let mut shelf = Shelf::new();
    let first = ticket(shelf.want(Some(song("One"))));
    shelf.answer(first, lines(&["a"]));
    assert!(matches!(shelf.want(Some(song("Two"))), Want::Ask(_)));
    assert!(shelf.lines().is_empty());
}

#[test]
fn no_song_clears_the_shelf_and_asks_nothing() {
    let mut shelf = Shelf::new();
    assert_eq!(shelf.want(None), Want::Same);
    let first = ticket(shelf.want(Some(song("One"))));
    shelf.answer(first, lines(&["a"]));
    assert_eq!(shelf.want(None), Want::Cleared);
    assert!(shelf.lines().is_empty());
    assert!(!shelf.waiting());
    assert_eq!(shelf.want(None), Want::Same);
}

#[test]
fn no_song_while_waiting_drops_the_answer_when_it_comes() {
    let mut shelf = Shelf::new();
    let first = ticket(shelf.want(Some(song("One"))));
    assert_eq!(shelf.want(None), Want::Cleared);
    assert!(!shelf.answer(first, lines(&["late"])));
    assert!(shelf.lines().is_empty());
}

#[test]
fn going_back_to_a_song_asks_again_and_ignores_the_first_asking() {
    let mut shelf = Shelf::new();
    let first = ticket(shelf.want(Some(song("One"))));
    shelf.want(Some(song("Two")));
    let again = ticket(shelf.want(Some(song("One"))));
    assert!(!shelf.answer(first, lines(&["old"])));
    assert!(shelf.answer(again, lines(&["new"])));
    assert_eq!(shelf.lines(), lines(&["new"]).as_slice());
}

#[test]
fn a_song_with_no_lyrics_is_not_asked_about_again() {
    let mut shelf = Shelf::new();
    let first = ticket(shelf.want(Some(song("One"))));
    assert!(shelf.answer(first, Vec::new()));
    assert!(!shelf.waiting());
    assert_eq!(shelf.want(Some(song("One"))), Want::Same);
}

#[test]
fn a_second_answer_for_the_same_asking_is_dropped() {
    let mut shelf = Shelf::new();
    let first = ticket(shelf.want(Some(song("One"))));
    assert!(shelf.answer(first, lines(&["a"])));
    assert!(!shelf.answer(first, lines(&["b"])));
    assert_eq!(shelf.lines(), lines(&["a"]).as_slice());
}

fn with_length(title: &str, duration_ms: u64) -> Song {
    Song { duration_ms, ..song(title) }
}

#[test]
fn a_corrected_length_is_asked_about_again_while_there_are_no_lyrics() {
    // Players often give the new title first and the new length a moment later.
    let mut shelf = Shelf::new();
    let stale = ticket(shelf.want(Some(with_length("One", 180_000))));
    let right = ticket(shelf.want(Some(with_length("One", 200_000))));
    assert!(!shelf.answer(stale, lines(&["wrong"])));
    assert!(shelf.answer(right, lines(&["right"])));
    assert_eq!(shelf.song().unwrap().duration_ms, 200_000);
}

#[test]
fn a_changing_length_does_not_disturb_lyrics_already_found() {
    let mut shelf = Shelf::new();
    let first = ticket(shelf.want(Some(with_length("One", 200_000))));
    shelf.answer(first, lines(&["a"]));
    assert_eq!(shelf.want(Some(with_length("One", 200_900))), Want::Same);
    assert_eq!(shelf.want(Some(with_length("One", 260_000))), Want::Same);
    assert_eq!(shelf.lines(), lines(&["a"]).as_slice());
}

#[test]
fn a_length_that_keeps_changing_is_not_asked_about_for_ever() {
    // A live stream grows by the second; that must not become a request a second.
    let mut shelf = Shelf::new();
    let mut asked = 0;
    for second in 0..600u64 {
        if let Want::Ask(ticket) = shelf.want(Some(with_length("Live", 60_000 + second * 1000))) {
            asked += 1;
            shelf.answer(ticket, Vec::new());
        }
    }
    assert!(asked <= 3, "asked {asked} times");
}

#[test]
fn another_song_gets_its_full_number_of_askings() {
    let mut shelf = Shelf::new();
    for second in 0..10u64 {
        shelf.want(Some(with_length("Live", 60_000 + second * 1000)));
    }
    assert!(matches!(shelf.want(Some(song("Two"))), Want::Ask(_)));
    assert!(matches!(shelf.want(Some(with_length("Two", 300_000))), Want::Ask(_)));
}
