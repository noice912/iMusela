use app_core::media::{is_dj_talking, SourceApp, Track};
use app_core::open::{is_dj_button, may_open, spotify_dj};

fn track(title: &str, artist: &str) -> Track {
    Track { title: title.into(), artist: artist.into(), album: String::new(), duration_ms: Some(20_000), artwork: None }
}

#[test]
fn the_dj_has_one_link_and_no_other_playlist_is_opened() {
    assert_eq!(spotify_dj(), "spotify:playlist:37i9dQZF1EYkqdzj48dyYq");
    assert!(may_open(&spotify_dj()));
    assert!(!may_open("spotify:playlist:37i9dQZF1DXcBWIGoYBM5M"));
    assert!(!may_open("spotify:playlist:37i9dQZF1EYkqdzj48dyYq:play"));
    assert!(!may_open("spotify:playlist:"));
}

#[test]
fn the_button_that_starts_the_dj_is_known_by_its_name() {
    // The DJ as Spotify's library lists it, pinned or not, and its page's play button.
    for name in ["DJ Pinned Click to start listening", "DJ Click to start listening", "Play DJ", "play dj"] {
        assert!(is_dj_button(name), "{name}");
    }
    for name in [
        "DJ mix Playlist • Noice",
        "Play DJ Khaled",
        "Play",
        "Play Message by Internet Money, TyFontaine",
        "Liked Songs Click to start listening",
        "",
    ] {
        assert!(!is_dj_button(name), "{name}");
    }
}

#[test]
fn the_dj_talking_is_told_from_a_song() {
    for (title, artist) in [("DJ", "Spotify"), ("DJ X", ""), ("dj x", "Spotify"), ("Something", "DJ"), ("Up next", "DJ X")] {
        assert!(is_dj_talking(&SourceApp::Spotify, &track(title, artist)), "{title} by {artist}");
    }
    for (title, artist) in [("Lemonade", "Internet Money"), ("Wild Thoughts", "DJ Khaled"), ("DJ Got Us Fallin' In Love", "Usher")] {
        assert!(!is_dj_talking(&SourceApp::Spotify, &track(title, artist)), "{title} by {artist}");
    }
    // Only Spotify has the DJ.
    assert!(!is_dj_talking(&SourceApp::AppleMusic, &track("DJ", "Spotify")));
}
