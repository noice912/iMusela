use app_core::media::SourceApp;
use app_core::open::{link_for, may_open, play_on, PLAY_ON};

const PAGE: &str = "https://music.apple.com/us/album/one-more-time/697194953?i=697195462&uo=4";

#[test]
fn spotify_gets_its_own_search_for_the_song() {
    let link = link_for(&SourceApp::Spotify, "One More Time", "Daft Punk", None);
    assert_eq!(link.as_deref(), Some("spotify:search:Daft%20Punk%20One%20More%20Time"));
}

#[test]
fn spotify_gets_its_search_even_when_the_page_in_apple_music_is_known() {
    let link = link_for(&SourceApp::Spotify, "One More Time", "Daft Punk", Some(PAGE));
    assert_eq!(link.as_deref(), Some("spotify:search:Daft%20Punk%20One%20More%20Time"));
}

#[test]
fn apple_music_gets_the_songs_own_page() {
    let link = link_for(&SourceApp::AppleMusic, "One More Time", "Daft Punk", Some(PAGE));
    assert_eq!(
        link.as_deref(),
        Some("music://music.apple.com/us/album/one-more-time/697194953?i=697195462&uo=4")
    );
}

#[test]
fn apple_music_gets_a_search_when_the_page_is_unknown_or_not_to_be_trusted() {
    let wanted = Some("music://music.apple.com/search?term=Daft%20Punk%20One%20More%20Time");
    assert_eq!(link_for(&SourceApp::AppleMusic, "One More Time", "Daft Punk", None).as_deref(), wanted);
    let elsewhere = Some("https://example.com/us/album/x/1");
    assert_eq!(
        link_for(&SourceApp::AppleMusic, "One More Time", "Daft Punk", elsewhere).as_deref(),
        wanted
    );
}

#[test]
fn odd_characters_stay_inside_the_one_link() {
    let link = link_for(&SourceApp::Spotify, "100% \"Pure\" & #1: a/b?", "Beyoncé", None).unwrap();
    assert_eq!(
        link,
        "spotify:search:Beyonc%C3%A9%20100%25%20%22Pure%22%20%26%20%231%3A%20a%2Fb%3F"
    );
    assert!(may_open(&link));
    let apple = link_for(&SourceApp::AppleMusic, "a&b=c #d", "x y", None).unwrap();
    assert_eq!(apple, "music://music.apple.com/search?term=x%20y%20a%26b%3Dc%20%23d");
    assert!(may_open(&apple));
}

#[test]
fn a_song_with_no_artist_is_searched_by_its_title_alone() {
    let link = link_for(&SourceApp::Spotify, " Title ", "  ", None);
    assert_eq!(link.as_deref(), Some("spotify:search:Title"));
}

#[test]
fn no_link_without_a_title_or_for_an_app_that_cannot_be_opened_this_way() {
    assert_eq!(link_for(&SourceApp::Spotify, " ", "Artist", None), None);
    assert_eq!(link_for(&SourceApp::Browser("Chrome".into()), "T", "A", Some(PAGE)), None);
    assert_eq!(link_for(&SourceApp::Other("vlc.exe".into()), "T", "A", None), None);
}

#[test]
fn only_the_two_shapes_built_here_may_be_opened() {
    assert!(may_open("spotify:search:Daft%20Punk"));
    assert!(may_open("music://music.apple.com/us/album/x/1?i=2&uo=4"));
    for link in [
        "",
        "spotify:track:123",
        "spotify:search:",
        "spotify:search:a b",
        "spotify:search:a\"b",
        "spotify:search:a:b",
        "https://music.apple.com/us/album/x/1",
        "music://music.apple.com.evil.example/x",
        "music://music.apple.com/x y",
        "music://music.apple.com/x\"y",
        "music://example.com/x",
        "file:///C:/Windows/System32/calc.exe",
        "C:\\Windows\\System32\\calc.exe",
        "cmd /c calc",
        "ms-settings:",
    ] {
        assert!(!may_open(link), "{link:?} must not be opened");
    }
    let long = format!("spotify:search:{}", "a".repeat(2_000));
    assert!(!may_open(&long));
}

#[test]
fn a_very_long_name_is_cut_so_the_link_can_still_be_opened() {
    let title = "é".repeat(400);
    let link = link_for(&SourceApp::Spotify, &title, "Artist", None).expect("a link");
    assert!(may_open(&link));
    assert!(link.starts_with("spotify:search:Artist%20%C3%A9"));
    // Cut between letters, never in the middle of one.
    assert!(link.ends_with("%C3%A9"));
}

#[test]
fn imusela_s_own_pages_open_and_no_other_web_page_does() {
    use app_core::open::{CHANGES_PAGE, HELP_PAGE, KEYS_PAGE, PRIVACY_PAGE, PROBLEM_PAGE, PROJECT_PAGE, TERMS_PAGE};
    assert_eq!(HELP_PAGE, "https://github.com/noice912/iMusela/blob/main/docs/README.md");
    assert_eq!(KEYS_PAGE, "https://github.com/noice912/iMusela/blob/main/docs/keyboard.md");
    for page in [PROJECT_PAGE, HELP_PAGE, KEYS_PAGE, CHANGES_PAGE, PRIVACY_PAGE, TERMS_PAGE, PROBLEM_PAGE] {
        assert!(page.starts_with("https://github.com/noice912/iMusela"));
        assert!(may_open(page), "{page}");
    }
    for page in [
        "https://github.com/noice912/iMusela/",
        "https://github.com/noice912/iMusela?x=1",
        "https://github.com/noice912/iMusela.evil.example",
        "https://github.com/someone/else",
        "http://github.com/noice912/iMusela",
        "https://example.com",
    ] {
        assert!(!may_open(page), "{page}");
    }
}

#[test]
fn every_app_to_play_on_is_known_by_its_word() {
    assert_eq!(play_on("spotify"), Some(SourceApp::Spotify));
    assert_eq!(play_on("apple-music"), Some(SourceApp::AppleMusic));
    assert_eq!(play_on("youtube-music"), Some(SourceApp::Browser("YouTube Music".into())));
    assert_eq!(play_on("bandcamp"), Some(SourceApp::Browser("Bandcamp".into())));
    assert_eq!(play_on("imusela"), Some(SourceApp::Other("iMusela".into())));
    for key in PLAY_ON {
        assert!(play_on(key).is_some(), "{key}");
    }
}

#[test]
fn no_other_word_names_an_app_to_play_on() {
    for key in ["", "auto", "Spotify", "tidal", "youtube", "spotify "] {
        assert_eq!(play_on(key), None, "{key:?}");
    }
}
