//! Doing nothing when nothing plays: ten seconds after the music stops there
//! are no lights and no listening; a shorter pause changes nothing.

use app_core::displays::{reconcile, Display, WindowAction};
use app_core::media::{Session, SourceApp};
use app_core::settings::Settings;
use app_core::state::{State, IDLE_AFTER_MS};

fn session(id: &str, playing: bool) -> Session {
    Session {
        id: id.into(),
        app: SourceApp::Other(id.into()),
        track: None,
        playing,
        position_ms: 0,
        position_stamp_ms: None,
    }
}

fn display(id: &str) -> Display {
    Display { id: id.into(), x: 0, y: 0, width: 1920, height: 1080, scale: 1.0 }
}

/// What happens to two open lights at this moment.
fn light_actions(state: &State, now: u64) -> Vec<WindowAction> {
    let displays = [display("one"), display("two")];
    reconcile(&displays, &displays, &Settings::default(), state.is_active(now))
}

#[test]
fn the_wait_is_ten_seconds() {
    assert_eq!(IDLE_AFTER_MS, 10_000);
}

#[test]
fn ten_seconds_after_the_music_stops_the_lights_close_and_the_listening_stops() {
    let mut state = State::new(None);
    state.update(vec![session("a", true)], 1_000);
    state.update(vec![session("a", false)], 5_000);

    assert!(state.is_active(14_999));
    assert!(!state.is_active(15_000));
    assert_eq!(
        light_actions(&state, 15_000),
        vec![WindowAction::Close("one".into()), WindowAction::Close("two".into())]
    );
    assert!(state.listen_to(15_000).is_none());
}

#[test]
fn a_pause_shorter_than_ten_seconds_keeps_everything_alive() {
    let mut state = State::new(None);
    state.update(vec![session("a", true)], 1_000);
    state.update(vec![session("a", false)], 5_000);

    assert!(state.is_active(14_000));
    assert_eq!(light_actions(&state, 14_000), vec![]);
    assert_eq!(state.listen_to(14_000).map(|s| s.id.as_str()), Some("a"));

    state.update(vec![session("a", true)], 14_000);
    assert!(state.is_active(60_000));
    assert_eq!(light_actions(&state, 60_000), vec![]);
    assert_eq!(state.listen_to(60_000).map(|s| s.id.as_str()), Some("a"));
}

#[test]
fn a_session_starting_to_play_leaves_idle_at_once() {
    let mut state = State::new(None);
    state.update(vec![session("a", true)], 0);
    state.update(vec![session("a", false)], 1_000);
    assert!(!state.is_active(100_000));

    state.update(vec![session("a", false), session("b", true)], 100_000);
    assert!(state.is_active(100_000));
    assert_eq!(state.listen_to(100_000).map(|s| s.id.as_str()), Some("b"));
}

#[test]
fn it_starts_idle() {
    let mut state = State::new(None);
    assert!(!state.is_active(0));
    assert!(state.listen_to(0).is_none());
    // A paused song that was never heard playing does not wake anything.
    state.update(vec![session("a", false)], 500);
    assert!(!state.is_active(500));
    assert!(state.listen_to(500).is_none());
}

#[test]
fn the_ten_seconds_count_from_the_pause_not_from_the_last_update() {
    // Some players send nothing between the start of a song and the pause.
    let mut state = State::new(None);
    state.update(vec![session("a", true)], 0);
    state.update(vec![session("a", false)], 180_000);
    assert!(state.is_active(189_999));
    assert!(!state.is_active(190_000));
}

#[test]
fn a_player_that_closes_counts_as_stopping() {
    let mut state = State::new(None);
    state.update(vec![session("a", true)], 0);
    state.update(vec![], 2_000);
    assert!(state.is_active(11_999));
    assert!(!state.is_active(12_000));
    assert!(state.listen_to(5_000).is_none());
}

#[test]
fn only_the_followed_source_keeps_the_light_awake() {
    // The user chose a source; while it is paused, other music does not count.
    let mut state = State::new(Some("a".into()));
    state.update(vec![session("a", false), session("b", true)], 0);
    assert!(!state.is_active(0));

    // Letting go of the choice follows the playing one at once.
    state.set_user_choice(None, 3_000);
    assert!(state.is_active(3_000));
    assert_eq!(state.listen_to(3_000).map(|s| s.id.as_str()), Some("b"));

    // Choosing the paused one again starts the ten seconds.
    state.set_user_choice(Some("a".into()), 4_000);
    assert!(state.is_active(13_999));
    assert!(!state.is_active(14_000));
}

#[test]
fn idle_at_says_when_to_look_again() {
    let mut state = State::new(None);
    assert_eq!(state.idle_at(), None, "nothing has played");

    state.update(vec![session("a", true)], 1_000);
    assert_eq!(state.idle_at(), None, "playing: no end in sight");

    state.update(vec![session("a", false)], 5_000);
    assert_eq!(state.idle_at(), Some(15_000));
}
