use app_core::inapp::{fold, is_engine, InAppReport, ENGINE_ID, NAME};
use app_core::media::{Session, SourceApp, Track};

fn report(playing: bool) -> InAppReport {
    InAppReport {
        title: "One More Time".into(),
        artist: "Daft Punk".into(),
        album: "Discovery".into(),
        duration_ms: Some(320_000),
        position_ms: 61_000,
        playing,
        ended: false,
        stamp_ms: 5_000,
    }
}

fn spotify() -> Session {
    Session {
        id: "Spotify.exe".into(),
        app: SourceApp::Spotify,
        track: None,
        playing: false,
        position_ms: 0,
        position_stamp_ms: None,
    }
}

#[test]
fn what_plays_in_imusela_is_a_session_of_its_own() {
    let sessions = fold(vec![spotify()], Some(&report(true)));
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[0], spotify());
    assert_eq!(
        sessions[1],
        Session {
            id: ENGINE_ID.into(),
            app: SourceApp::Other(NAME.into()),
            track: Some(Track {
                title: "One More Time".into(),
                artist: "Daft Punk".into(),
                album: "Discovery".into(),
                duration_ms: Some(320_000),
                artwork: None,
            }),
            playing: true,
            position_ms: 61_000,
            position_stamp_ms: Some(5_000),
        }
    );
}

#[test]
fn nothing_played_in_imusela_adds_nothing() {
    assert_eq!(fold(vec![spotify()], None), vec![spotify()]);
}

#[test]
fn a_paused_song_stays_until_another_is_played() {
    let sessions = fold(Vec::new(), Some(&report(false)));
    assert_eq!(sessions.len(), 1);
    assert!(!sessions[0].playing);
}

/// What Windows reports for a window of the app's own playing with sound.
fn own_window() -> Session {
    Session {
        id: "msedgewebview2.exe".into(),
        app: app_core::media::source_app_from_id("msedgewebview2.exe"),
        track: Some(Track {
            title: "Daft Punk - One More Time (Official Video)".into(),
            artist: "Daft Punk".into(),
            album: String::new(),
            duration_ms: None,
            artwork: None,
        }),
        playing: true,
        position_ms: 61_000,
        position_stamp_ms: None,
    }
}

#[test]
fn its_own_window_is_not_followed_in_place_of_the_in_app_player() {
    let sessions = fold(vec![spotify(), own_window()], Some(&report(true)));
    let ids: Vec<&str> = sessions.iter().map(|session| session.id.as_str()).collect();
    assert_eq!(ids, ["Spotify.exe", ENGINE_ID]);
    assert_eq!(app_core::media::pick_followed(&sessions, None, None).as_deref(), Some(ENGINE_ID));
}

#[test]
fn another_apps_window_stays_while_nothing_plays_in_imusela() {
    assert_eq!(fold(vec![own_window()], None), vec![own_window()]);
}

#[test]
fn only_its_own_id_is_the_in_app_player() {
    assert!(is_engine(ENGINE_ID));
    assert!(!is_engine("Spotify.exe"));
    assert!(!is_engine(""));
}

use app_core::inapp::{Back, Queue, QueuedSong};

fn songs(names: &[&str]) -> Vec<QueuedSong> {
    names
        .iter()
        .map(|name| QueuedSong { title: name.to_string(), artist: "A".into(), album: String::new(), spotify_id: None, duration_ms: None })
        .collect()
}

#[test]
fn a_queue_starts_at_the_song_picked() {
    let queue = Queue::new(songs(&["one", "two", "three"]), 1);
    assert_eq!(queue.current().map(|song| song.title.as_str()), Some("two"));
    assert_eq!(Queue::new(songs(&["one"]), 5).current().map(|song| song.title.as_str()), Some("one"));
    assert_eq!(Queue::new(Vec::new(), 0).current(), None);
}

#[test]
fn next_goes_on_until_the_end() {
    let mut queue = Queue::new(songs(&["one", "two"]), 0);
    assert_eq!(queue.advance().map(|song| song.title), Some("two".to_string()));
    assert_eq!(queue.advance(), None);
    assert_eq!(queue.current().map(|song| song.title.as_str()), Some("two"));
}

#[test]
fn previous_starts_the_song_again_once_it_is_under_way() {
    let mut queue = Queue::new(songs(&["one", "two"]), 1);
    assert_eq!(queue.back(3_001), Back::Restart);
    assert_eq!(queue.back(2_000), Back::Song(songs(&["one"]).remove(0)));
    assert_eq!(queue.current().map(|song| song.title.as_str()), Some("one"));
    // The first song has nothing before it.
    assert_eq!(queue.back(0), Back::Restart);
}
