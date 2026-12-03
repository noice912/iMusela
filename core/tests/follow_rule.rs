use app_core::media::{pick_followed, source_app_from_id, Session, SourceApp, Track};

fn session(id: &str, app: SourceApp, playing: bool) -> Session {
    Session {
        id: id.into(),
        app,
        track: Some(Track {
            title: "Song".into(),
            artist: "Artist".into(),
            album: String::new(),
            duration_ms: None,
            artwork: None,
        }),
        playing,
        position_ms: 0,
        position_stamp_ms: None,
    }
}

#[test]
fn user_choice_wins_even_when_paused_and_another_plays() {
    let sessions = [
        session("spotify", SourceApp::Spotify, true),
        session("chrome", SourceApp::Browser("Chrome".into()), false),
    ];
    assert_eq!(
        pick_followed(&sessions, Some("chrome"), Some("spotify")),
        Some("chrome".into())
    );
}

#[test]
fn last_followed_stays_followed_among_two_playing() {
    let sessions = [
        session("applemusic", SourceApp::AppleMusic, true),
        session("spotify", SourceApp::Spotify, true),
    ];
    assert_eq!(
        pick_followed(&sessions, None, Some("spotify")),
        Some("spotify".into())
    );
}

#[test]
fn nothing_playing_gives_none() {
    let sessions = [
        session("spotify", SourceApp::Spotify, false),
        session("chrome", SourceApp::Browser("Chrome".into()), false),
    ];
    assert_eq!(pick_followed(&sessions, None, Some("spotify")), None);
    assert_eq!(pick_followed(&[], None, None), None);
}

#[test]
fn session_without_title_or_artist_is_followable() {
    let mut empty = session("other", SourceApp::Other("other".into()), true);
    empty.track = Some(Track {
        title: String::new(),
        artist: String::new(),
        album: String::new(),
        duration_ms: None,
        artwork: None,
    });
    let mut no_props = session("bare", SourceApp::Other("bare".into()), true);
    no_props.track = None;
    assert_eq!(pick_followed(&[empty], None, None), Some("other".into()));
    assert_eq!(pick_followed(&[no_props], None, None), Some("bare".into()));
}

#[test]
fn single_playing_session_is_followed() {
    let sessions = [
        session("spotify", SourceApp::Spotify, false),
        session("chrome", SourceApp::Browser("Chrome".into()), true),
    ];
    assert_eq!(pick_followed(&sessions, None, None), Some("chrome".into()));
}

#[test]
fn several_playing_follow_order_is_apple_spotify_browser_other() {
    let sessions = [
        session("x", SourceApp::Other("x".into()), true),
        session("chrome", SourceApp::Browser("Chrome".into()), true),
        session("spotify", SourceApp::Spotify, true),
        session("am", SourceApp::AppleMusic, true),
    ];
    assert_eq!(pick_followed(&sessions, None, None), Some("am".into()));
    assert_eq!(pick_followed(&sessions[..3], None, None), Some("spotify".into()));
    assert_eq!(pick_followed(&sessions[..2], None, None), Some("chrome".into()));
}

#[test]
fn missing_user_choice_falls_through_to_the_rest() {
    let sessions = [session("spotify", SourceApp::Spotify, true)];
    assert_eq!(
        pick_followed(&sessions, Some("gone"), None),
        Some("spotify".into())
    );
}

#[test]
fn source_app_is_decided_from_the_id() {
    assert_eq!(source_app_from_id("Spotify.exe"), SourceApp::Spotify);
    assert_eq!(
        source_app_from_id("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"),
        SourceApp::Spotify
    );
    assert_eq!(
        source_app_from_id("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App"),
        SourceApp::AppleMusic
    );
    assert_eq!(source_app_from_id("Chrome"), SourceApp::Browser("Chrome".into()));
    assert_eq!(source_app_from_id("MSEdge"), SourceApp::Browser("Edge".into()));
    assert_eq!(source_app_from_id("firefox.exe"), SourceApp::Browser("Firefox".into()));
    assert_eq!(source_app_from_id("Brave"), SourceApp::Browser("Brave".into()));
    assert_eq!(source_app_from_id("opera.exe"), SourceApp::Browser("Opera".into()));
    assert_eq!(source_app_from_id("Vivaldi"), SourceApp::Browser("Vivaldi".into()));
    assert_eq!(source_app_from_id("Arc.exe"), SourceApp::Browser("Arc".into()));
    assert_eq!(source_app_from_id("vlc.exe"), SourceApp::Other("vlc.exe".into()));
}
