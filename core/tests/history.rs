use app_core::history::{cover_name, load, save, stray_covers, History, Played, MOST_KEPT};

fn song(title: &str) -> Played {
    Played { title: title.into(), artist: "Artist".into(), album: "Album".into(), app: "Spotify.exe".into(), at_ms: 0 }
}

/// Plays `title` from `from` to `to` (milliseconds), then stops looking at it.
fn listen(history: &mut History, title: &str, from: u64, to: u64) -> bool {
    let played = song(title);
    let mut changed = history.see(from, Some((&played, true)));
    changed |= history.see(to, Some((&played, true)));
    changed |= history.see(to, None);
    changed
}

#[test]
fn a_song_joins_after_fifteen_seconds_of_playing() {
    let mut history = History::default();
    assert!(listen(&mut history, "One", 0, 15_000));
    assert_eq!(history.list(), &[song("One")]);
}

#[test]
fn a_song_that_was_skipped_stays_out() {
    let mut history = History::default();
    assert!(!listen(&mut history, "One", 0, 14_000));
    assert!(history.list().is_empty());
}

#[test]
fn the_song_joins_while_it_is_still_playing_once_it_has_played_long_enough() {
    let mut history = History::default();
    let one = song("One");
    assert!(!history.see(0, Some((&one, true))));
    assert!(history.see(20_000, Some((&one, true))));
    // Seen again later, nothing more happens.
    assert!(!history.see(40_000, Some((&one, true))));
    assert_eq!(history.list().len(), 1);
}

#[test]
fn time_spent_paused_does_not_count() {
    let mut history = History::default();
    let one = song("One");
    history.see(0, Some((&one, true)));
    history.see(5_000, Some((&one, false)));
    // A long pause, then five more seconds of playing: ten in all.
    history.see(60_000, Some((&one, true)));
    assert!(!history.see(65_000, Some((&one, true))));
    assert!(history.list().is_empty());
    // Five more make fifteen.
    assert!(history.see(70_000, Some((&one, true))));
}

#[test]
fn another_song_starts_counting_afresh() {
    let mut history = History::default();
    let (one, two) = (song("One"), song("Two"));
    history.see(0, Some((&one, true)));
    history.see(10_000, Some((&two, true)));
    assert!(!history.see(20_000, Some((&two, true))));
    assert!(history.list().is_empty());
}

#[test]
fn the_newest_is_first_and_a_repeat_moves_to_the_front() {
    let mut history = History::default();
    listen(&mut history, "One", 0, 20_000);
    listen(&mut history, "Two", 30_000, 50_000);
    assert_eq!(history.list(), &[song("Two"), song("One")]);
    listen(&mut history, "One", 60_000, 80_000);
    assert_eq!(history.list(), &[song("One"), song("Two")]);
}

#[test]
fn the_same_song_in_another_app_is_another_entry() {
    let mut history = History::default();
    listen(&mut history, "One", 0, 20_000);
    let elsewhere = Played { app: "AppleMusic".into(), ..song("One") };
    history.see(30_000, Some((&elsewhere, true)));
    history.see(50_000, Some((&elsewhere, true)));
    assert_eq!(history.list().len(), 2);
}

#[test]
fn a_song_without_a_title_is_not_kept() {
    let mut history = History::default();
    assert!(!listen(&mut history, "  ", 0, 60_000));
    assert!(history.list().is_empty());
}

#[test]
fn only_the_newest_are_kept() {
    let mut history = History::default();
    for number in 0..(MOST_KEPT as u64 + 5) {
        listen(&mut history, &format!("Song {number}"), number * 100_000, number * 100_000 + 20_000);
    }
    assert_eq!(history.list().len(), MOST_KEPT);
    assert_eq!(history.list()[0].title, format!("Song {}", MOST_KEPT + 4));
}

#[test]
fn it_survives_being_saved_and_loaded() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.json");
    let mut history = History::default();
    listen(&mut history, "One", 0, 20_000);
    listen(&mut history, "Zwei & drei #4 \"x\"", 30_000, 50_000);
    save(&path, &history).unwrap();
    assert_eq!(load(&path).list(), history.list());
}

#[test]
fn a_missing_or_broken_file_gives_an_empty_list() {
    let dir = tempfile::tempdir().unwrap();
    assert!(load(&dir.path().join("none.json")).list().is_empty());
    let broken = dir.path().join("broken.json");
    std::fs::write(&broken, "{ not json").unwrap();
    assert!(load(&broken).list().is_empty());
}

#[test]
fn a_file_with_too_much_in_it_is_cut_down() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.json");
    let many: Vec<Played> = (0..500).map(|number| song(&format!("Song {number}"))).collect();
    std::fs::write(&path, serde_json::to_string(&many).unwrap()).unwrap();
    let loaded = load(&path);
    assert_eq!(loaded.list().len(), MOST_KEPT);
    assert_eq!(loaded.list()[0].title, "Song 0");
    // Names of absurd length are cut as well.
    let long = vec![song(&"x".repeat(5_000))];
    std::fs::write(&path, serde_json::to_string(&long).unwrap()).unwrap();
    assert!(load(&path).list()[0].title.chars().count() <= 300);
}

#[test]
fn a_song_keeps_one_cover_named_by_the_song() {
    let one = song("Midnight City");
    let mut elsewhere = one.clone();
    elsewhere.app = "chrome.exe".into();
    let mut shouted = one.clone();
    shouted.title = "MIDNIGHT CITY".into();
    // The same song in another app, or written in capitals, shares the cover.
    assert_eq!(cover_name(&one), cover_name(&elsewhere));
    assert_eq!(cover_name(&one), cover_name(&shouted));
    assert_ne!(cover_name(&one), cover_name(&song("Wait")));
    let name = cover_name(&one);
    assert!(name.ends_with(".jpg"));
    assert!(name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.'));
}

#[test]
fn covers_of_songs_no_longer_listed_are_strays() {
    let mut history = History::default();
    assert!(listen(&mut history, "Kept", 0, 20_000));
    let kept = cover_name(&song("Kept"));
    let gone = cover_name(&song("Gone"));
    let files = [kept.as_str(), gone.as_str(), "notes.txt"];
    assert_eq!(stray_covers(files, &history), vec![gone.clone()]);
}

#[test]
fn clearing_empties_the_list_and_the_song_playing_is_not_put_back() {
    let mut history = History::default();
    listen(&mut history, "One", 0, 15_000);
    let two = song("Two");
    history.see(20_000, Some((&two, true)));
    assert!(history.see(40_000, Some((&two, true))));
    assert!(history.clear());
    assert!(history.list().is_empty());
    // Still the same song: it was already counted, so it stays out.
    assert!(!history.see(60_000, Some((&two, true))));
    assert!(history.list().is_empty());
    assert!(!history.clear(), "nothing left to clear");
    // The next song joins as usual.
    assert!(listen(&mut history, "Three", 70_000, 90_000));
    assert_eq!(history.list(), &[song("Three")]);
}

#[test]
fn a_song_kept_says_when_it_was_heard() {
    let mut history = History::default();
    let mut one = song("One");
    one.at_ms = 1_700_000_000_000;
    history.see(0, Some((&one, true)));
    one.at_ms = 1_700_000_020_000;
    assert!(history.see(20_000, Some((&one, true))));
    assert_eq!(history.list()[0].at_ms, 1_700_000_020_000);
}

#[test]
fn when_it_was_heard_does_not_make_it_another_song() {
    let early = Played { at_ms: 1, ..song("One") };
    let late = Played { at_ms: 2, ..song("One") };
    assert_eq!(early, late);
    // Heard again later, it moves to the front with the new time, once.
    let mut history = History::default();
    history.see(0, Some((&early, true)));
    history.see(20_000, Some((&early, true)));
    listen(&mut history, "Two", 30_000, 50_000);
    history.see(60_000, Some((&late, true)));
    history.see(80_000, Some((&late, true)));
    assert_eq!(history.list().len(), 2);
    assert_eq!(history.list()[0].title, "One");
    assert_eq!(history.list()[0].at_ms, 2);
}

#[test]
fn when_it_was_heard_is_saved_and_an_older_file_without_it_still_loads() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.json");
    let mut history = History::default();
    let one = Played { at_ms: 1_700_000_000_000, ..song("One") };
    history.see(0, Some((&one, true)));
    history.see(20_000, Some((&one, true)));
    save(&path, &history).unwrap();
    assert_eq!(load(&path).list()[0].at_ms, 1_700_000_000_000);

    std::fs::write(&path, r#"[{"title":"Old","artist":"A","album":"B","app":"Spotify.exe"}]"#).unwrap();
    let old = load(&path);
    assert_eq!(old.list()[0].title, "Old");
    assert_eq!(old.list()[0].at_ms, 0);
}

#[test]
fn one_song_can_be_forgotten() {
    let mut history = History::default();
    listen(&mut history, "One", 0, 20_000);
    listen(&mut history, "Two", 30_000, 50_000);
    listen(&mut history, "Three", 60_000, 80_000);
    assert_eq!(history.forget(1).map(|song| song.title), Some("Two".into()));
    let titles: Vec<&str> = history.list().iter().map(|song| song.title.as_str()).collect();
    assert_eq!(titles, ["Three", "One"]);
    assert_eq!(history.forget(5), None);
    assert_eq!(history.list().len(), 2);
}

