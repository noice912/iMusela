//! Where the song is right now. Players say where they are only now and then;
//! the clock fills in the time between.

use app_core::lyrics::clock::PlayClock;
use app_core::media::{Session, SourceApp, Track};

/// The wall clock (milliseconds since 1970) when the app's own clock read 0.
const WALL_AT_START: u64 = 1_800_000_000_000;

fn wall(now_ms: u64) -> u64 {
    WALL_AT_START + now_ms
}

/// A session of a four-minute song. `reported_at` is on the app's clock.
fn session(title: &str, playing: bool, position_ms: u64, reported_at: Option<u64>) -> Session {
    Session {
        id: "player".into(),
        app: SourceApp::Spotify,
        track: Some(Track {
            title: title.into(),
            artist: "Artist".into(),
            album: "Album".into(),
            duration_ms: Some(240_000),
            artwork: None,
        }),
        playing,
        position_ms,
        position_stamp_ms: reported_at.map(wall),
    }
}

fn observe(clock: &mut PlayClock, session: &Session, now_ms: u64) -> bool {
    clock.observe(Some(session), now_ms, wall(now_ms))
}

#[test]
fn a_new_clock_is_at_the_start_and_not_playing() {
    let clock = PlayClock::new();
    assert_eq!(clock.position(5_000), 0);
    assert!(!clock.playing());
}

#[test]
fn it_runs_forward_while_the_song_plays() {
    let mut clock = PlayClock::new();
    assert!(observe(&mut clock, &session("A", true, 10_000, Some(1_000)), 1_000));
    assert!(clock.playing());
    assert_eq!(clock.position(1_000), 10_000);
    assert_eq!(clock.position(3_500), 12_500);
}

#[test]
fn it_stands_still_while_the_song_is_paused() {
    let mut clock = PlayClock::new();
    observe(&mut clock, &session("A", false, 10_000, Some(1_000)), 1_000);
    assert_eq!(clock.position(9_000), 10_000);
}

#[test]
fn a_report_made_three_seconds_ago_counts_as_three_seconds_further_on() {
    let mut clock = PlayClock::new();
    observe(&mut clock, &session("A", true, 10_000, Some(1_000)), 4_000);
    assert_eq!(clock.position(4_000), 13_000);
}

#[test]
fn an_old_report_of_a_paused_song_is_not_moved_on() {
    let mut clock = PlayClock::new();
    observe(&mut clock, &session("A", false, 10_000, Some(1_000)), 60_000);
    assert_eq!(clock.position(60_000), 10_000);
}

#[test]
fn a_report_without_a_time_counts_from_when_it_was_seen() {
    let mut clock = PlayClock::new();
    observe(&mut clock, &session("A", true, 10_000, None), 4_000);
    assert_eq!(clock.position(4_000), 10_000);
    assert_eq!(clock.position(5_000), 11_000);
}

#[test]
fn a_report_stamped_in_the_future_counts_from_when_it_was_seen() {
    let mut clock = PlayClock::new();
    observe(&mut clock, &session("A", true, 10_000, Some(9_000)), 4_000);
    assert_eq!(clock.position(4_000), 10_000);
}

#[test]
fn the_same_report_seen_again_changes_nothing() {
    let mut clock = PlayClock::new();
    let report = session("A", true, 10_000, Some(1_000));
    assert!(observe(&mut clock, &report, 1_000));
    // The system often sends everything again when something else changed.
    assert!(!observe(&mut clock, &report, 6_000));
    assert_eq!(clock.position(6_000), 15_000);
}

#[test]
fn pausing_with_no_new_report_stops_where_the_clock_had_got_to() {
    let mut clock = PlayClock::new();
    observe(&mut clock, &session("A", true, 10_000, Some(1_000)), 1_000);
    assert!(observe(&mut clock, &session("A", false, 10_000, Some(1_000)), 3_000));
    assert!(!clock.playing());
    assert_eq!(clock.position(3_000), 12_000);
    assert_eq!(clock.position(20_000), 12_000);
}

#[test]
fn resuming_with_no_new_report_carries_on_from_where_it_stopped() {
    let mut clock = PlayClock::new();
    observe(&mut clock, &session("A", true, 10_000, Some(1_000)), 1_000);
    observe(&mut clock, &session("A", false, 10_000, Some(1_000)), 3_000);
    assert!(observe(&mut clock, &session("A", true, 10_000, Some(1_000)), 10_000));
    assert_eq!(clock.position(10_000), 12_000);
    assert_eq!(clock.position(11_000), 13_000);
}

#[test]
fn a_seek_moves_the_clock_at_once() {
    let mut clock = PlayClock::new();
    observe(&mut clock, &session("A", true, 10_000, Some(1_000)), 1_000);
    assert!(observe(&mut clock, &session("A", true, 90_000, Some(5_000)), 5_000));
    assert_eq!(clock.position(5_000), 90_000);
    // And back again.
    assert!(observe(&mut clock, &session("A", true, 2_000, Some(7_000)), 7_000));
    assert_eq!(clock.position(7_500), 2_500);
}

#[test]
fn a_fresh_report_of_the_same_place_keeps_the_clock_right() {
    let mut clock = PlayClock::new();
    observe(&mut clock, &session("A", true, 10_000, Some(1_000)), 1_000);
    // Five seconds on the player says "15.2 seconds": the clock follows it.
    observe(&mut clock, &session("A", true, 15_200, Some(6_000)), 6_000);
    assert_eq!(clock.position(6_000), 15_200);
}

#[test]
fn a_new_song_starts_from_its_own_report() {
    let mut clock = PlayClock::new();
    observe(&mut clock, &session("A", true, 200_000, Some(1_000)), 1_000);
    assert!(observe(&mut clock, &session("B", true, 0, Some(8_000)), 8_000));
    assert_eq!(clock.position(9_000), 1_000);
}

#[test]
fn a_new_song_with_the_old_songs_report_starts_from_the_report_not_the_old_clock() {
    // Some players change the title first and the position a moment later.
    let mut clock = PlayClock::new();
    observe(&mut clock, &session("A", true, 200_000, Some(1_000)), 1_000);
    observe(&mut clock, &session("B", true, 200_000, Some(1_000)), 30_000);
    assert_eq!(clock.position(30_050), 50);
    assert!(observe(&mut clock, &session("B", true, 0, Some(30_100)), 30_100));
    assert_eq!(clock.position(31_100), 1_000);
}

#[test]
fn it_never_runs_past_the_end_of_the_song() {
    let mut clock = PlayClock::new();
    observe(&mut clock, &session("A", true, 238_000, Some(1_000)), 1_000);
    assert_eq!(clock.position(60_000), 240_000);
}

#[test]
fn nothing_followed_stops_the_clock() {
    let mut clock = PlayClock::new();
    observe(&mut clock, &session("A", true, 10_000, Some(1_000)), 1_000);
    assert!(clock.observe(None, 3_000, wall(3_000)));
    assert!(!clock.playing());
    assert_eq!(clock.position(9_000), 12_000);
    // Told once, not every time.
    assert!(!clock.observe(None, 4_000, wall(4_000)));
}
