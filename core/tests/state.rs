use app_core::media::{Session, SourceApp, Track};
use app_core::state::State;

fn session(id: &str, title: &str, playing: bool, position_ms: u64) -> Session {
    Session {
        id: id.into(),
        app: SourceApp::Other(id.into()),
        track: Some(Track {
            title: title.into(),
            artist: "A".into(),
            album: "B".into(),
            duration_ms: Some(1000),
            artwork: None,
        }),
        playing,
        position_ms,
        position_stamp_ms: None,
    }
}

#[test]
fn first_playing_session_becomes_followed() {
    let mut st = State::new(None);
    assert!(st.followed().is_none());
    assert!(st.update(vec![session("a", "t", true, 0)], 0));
    assert_eq!(st.followed().unwrap().id, "a");
    assert_eq!(st.sessions().len(), 1);
}

#[test]
fn position_change_alone_is_not_a_change() {
    let mut st = State::new(None);
    st.update(vec![session("a", "t", true, 0)], 0);
    assert!(!st.update(vec![session("a", "t", true, 5000)], 0));
    assert_eq!(st.followed().unwrap().position_ms, 5000);
}

#[test]
fn track_playing_and_artwork_changes_are_changes() {
    let mut st = State::new(None);
    st.update(vec![session("a", "t", true, 0)], 0);
    assert!(st.update(vec![session("a", "other", true, 0)], 0));
    assert!(st.update(vec![session("a", "other", false, 0)], 0));
    assert!(st.update(vec![session("a", "other", true, 0)], 0));
    let mut with_art = session("a", "other", true, 0);
    with_art.track.as_mut().unwrap().artwork = Some(vec![1, 2, 3]);
    assert!(st.update(vec![with_art], 0));
}

#[test]
fn followed_source_change_is_a_change_and_last_sticks() {
    let mut st = State::new(None);
    st.update(vec![session("a", "t", true, 0), session("b", "u", false, 0)], 0);
    // b starts playing too: a stays followed, nothing about a changed.
    assert!(!st.update(vec![session("a", "t", true, 0), session("b", "u", true, 0)], 0));
    assert_eq!(st.followed().unwrap().id, "a");
    // a stops: b takes over.
    assert!(st.update(vec![session("a", "t", false, 0), session("b", "u", true, 0)], 0));
    assert_eq!(st.followed().unwrap().id, "b");
}

#[test]
fn nothing_playing_clears_followed() {
    let mut st = State::new(None);
    st.update(vec![session("a", "t", true, 0)], 0);
    assert!(st.update(vec![session("a", "t", false, 0)], 0));
    assert!(st.followed().is_none());
}

#[test]
fn user_choice_is_used_and_can_change() {
    let mut st = State::new(Some("b".into()));
    st.update(vec![session("a", "t", true, 0), session("b", "u", false, 0)], 0);
    assert_eq!(st.followed().unwrap().id, "b");
    assert!(st.set_user_choice(None, 0));
    assert_eq!(st.followed().unwrap().id, "a");
    assert!(!st.set_user_choice(None, 0));
    assert!(st.set_user_choice(Some("b".into()), 0));
    assert_eq!(st.followed().unwrap().id, "b");
}
