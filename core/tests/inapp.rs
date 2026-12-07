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

#[test]
fn only_its_own_id_is_the_in_app_player() {
    assert!(is_engine(ENGINE_ID));
    assert!(!is_engine("Spotify.exe"));
    assert!(!is_engine(""));
}
