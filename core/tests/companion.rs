use std::io::Cursor;

use app_core::companion::{
    host_manifest, merge, parse, read_frame, search_message, write_frame, Message, Report, Site,
    EXTENSION_ID, HOST_NAME, MOST_FRAME_BYTES,
};
use app_core::media::{Session, SourceApp, Track};

fn report(title: &str) -> Report {
    Report {
        site: Site::YoutubeMusic,
        title: title.into(),
        artist: "Daft Punk".into(),
        album: "Discovery".into(),
        duration_ms: Some(320_000),
        position_ms: Some(42_000),
        playing: true,
        stamp_ms: 1_000,
    }
}

fn session(id: &str, app: SourceApp, title: &str, playing: bool) -> Session {
    Session {
        id: id.into(),
        app,
        track: Some(Track {
            title: title.into(),
            artist: "Daft Punk".into(),
            album: String::new(),
            duration_ms: None,
            artwork: Some(vec![1, 2, 3]),
        }),
        playing,
        position_ms: 0,
        position_stamp_ms: None,
    }
}

fn chrome(title: &str, playing: bool) -> Session {
    session("chrome.exe", SourceApp::Browser("Chrome".into()), title, playing)
}

// ---- Messages ----

#[test]
fn a_report_is_read_from_its_message() {
    let text = r#"{"type":"now","site":"youtube-music","title":"One More Time","artist":"Daft Punk",
        "album":"Discovery","duration_ms":320000,"position_ms":42000,"playing":true}"#;
    let Some(Message::Now(read)) = parse(text.as_bytes(), 1_000) else {
        panic!("not read");
    };
    assert_eq!(read, Report { title: "One More Time".into(), ..report("") });
}

#[test]
fn each_site_is_known_by_its_key_and_name() {
    for (key, site, name) in [
        ("youtube-music", Site::YoutubeMusic, "YouTube Music"),
        ("soundcloud", Site::SoundCloud, "SoundCloud"),
        ("amazon-music", Site::AmazonMusic, "Amazon Music"),
        ("bandcamp", Site::Bandcamp, "Bandcamp"),
    ] {
        assert_eq!(Site::from_key(key), Some(site));
        assert_eq!(site.key(), key);
        assert_eq!(site.name(), name);
        assert_eq!(Site::from_name(name), Some(site));
    }
    assert_eq!(Site::from_key("evil"), None);
    assert_eq!(Site::from_name("Chrome"), None);
}

#[test]
fn a_tab_that_stopped_says_gone() {
    assert_eq!(parse(br#"{"type":"gone"}"#, 0), Some(Message::Gone));
}

#[test]
fn a_report_with_nothing_playable_in_it_is_dropped() {
    for text in [
        r#"{"type":"now","site":"youtube-music","title":"  ","artist":"A","playing":true}"#,
        r#"{"type":"now","site":"somewhere-else","title":"T","artist":"A","playing":true}"#,
        r#"{"type":"now","title":"T"}"#,
        r#"{"type":"other"}"#,
        r#"["now"]"#,
        "not json",
        "",
    ] {
        assert_eq!(parse(text.as_bytes(), 0), None, "{text}");
    }
}

#[test]
fn what_a_page_says_is_cut_to_size_and_odd_numbers_are_made_safe() {
    let long = "x".repeat(5_000);
    let text = format!(
        r#"{{"type":"now","site":"soundcloud","title":"{long}","artist":"{long}","album":"{long}",
            "duration_ms":-5,"position_ms":1e30,"playing":"yes"}}"#
    );
    let Some(Message::Now(read)) = parse(text.as_bytes(), 0) else {
        panic!("not read");
    };
    assert_eq!(read.title.chars().count(), 300);
    assert_eq!(read.artist.chars().count(), 300);
    assert_eq!(read.album.chars().count(), 300);
    assert_eq!(read.duration_ms, None);
    assert_eq!(read.position_ms, None);
    assert!(!read.playing);
}

#[test]
fn a_position_past_the_end_is_held_at_the_end() {
    let text = r#"{"type":"now","site":"soundcloud","title":"T","artist":"A","duration_ms":1000,"position_ms":5000,"playing":true}"#;
    let Some(Message::Now(read)) = parse(text.as_bytes(), 0) else {
        panic!("not read");
    };
    assert_eq!(read.position_ms, Some(1_000));
}

// ---- Frames ----

#[test]
fn a_frame_goes_out_with_its_length_in_front_and_comes_back_whole() {
    let mut wire = Vec::new();
    write_frame(&mut wire, b"hello").unwrap();
    write_frame(&mut wire, b"").unwrap();
    write_frame(&mut wire, "zwei".as_bytes()).unwrap();
    assert_eq!(&wire[..9], &[5, 0, 0, 0, b'h', b'e', b'l', b'l', b'o']);
    let mut reader = Cursor::new(wire);
    assert_eq!(read_frame(&mut reader).unwrap(), Some(b"hello".to_vec()));
    assert_eq!(read_frame(&mut reader).unwrap(), Some(Vec::new()));
    assert_eq!(read_frame(&mut reader).unwrap(), Some(b"zwei".to_vec()));
    assert_eq!(read_frame(&mut reader).unwrap(), None);
}

#[test]
fn a_frame_that_is_too_large_is_skipped_and_the_next_one_still_read() {
    let mut wire = Vec::new();
    write_frame(&mut wire, &vec![b'x'; MOST_FRAME_BYTES + 1]).unwrap();
    write_frame(&mut wire, b"after").unwrap();
    let mut reader = Cursor::new(wire);
    // The oversized frame comes back empty, which parses to nothing.
    assert_eq!(read_frame(&mut reader).unwrap(), Some(Vec::new()));
    assert_eq!(read_frame(&mut reader).unwrap(), Some(b"after".to_vec()));
}

#[test]
fn a_frame_cut_off_in_the_middle_is_an_error_not_a_hang() {
    let mut reader = Cursor::new(vec![10, 0, 0, 0, b'a', b'b']);
    assert!(read_frame(&mut reader).is_err());
    let mut reader = Cursor::new(vec![10, 0]);
    assert!(read_frame(&mut reader).is_err());
}

// ---- Folding a report into the sessions ----

#[test]
fn the_report_gives_the_browsers_session_its_site_album_length_and_position() {
    let merged = merge(vec![chrome("One More Time", true)], Some(&report("One More Time")));
    let tab = &merged[0];
    assert_eq!(tab.id, "chrome.exe");
    assert_eq!(tab.app, SourceApp::Browser("YouTube Music".into()));
    let track = tab.track.as_ref().unwrap();
    assert_eq!(track.album, "Discovery");
    assert_eq!(track.duration_ms, Some(320_000));
    // The cover stays the one Windows gave.
    assert_eq!(track.artwork, Some(vec![1, 2, 3]));
    assert_eq!(tab.position_ms, 42_000);
    assert_eq!(tab.position_stamp_ms, Some(1_000));
}

#[test]
fn titles_are_compared_loosely() {
    let merged = merge(vec![chrome("one more time ", true)], Some(&report("One More Time")));
    assert_eq!(merged[0].app, SourceApp::Browser("YouTube Music".into()));
}

#[test]
fn with_two_browsers_the_report_goes_to_the_one_whose_title_matches() {
    let edge = session("msedge.exe", SourceApp::Browser("Edge".into()), "A podcast", true);
    let merged = merge(vec![edge, chrome("One More Time", true)], Some(&report("One More Time")));
    assert_eq!(merged[0].app, SourceApp::Browser("Edge".into()));
    assert_eq!(merged[1].app, SourceApp::Browser("YouTube Music".into()));
}

#[test]
fn a_report_that_matches_no_browser_changes_nothing() {
    let sessions = vec![
        chrome("Something else", true),
        session("Spotify.exe", SourceApp::Spotify, "One More Time", true),
    ];
    assert_eq!(merge(sessions.clone(), Some(&report("One More Time"))), sessions);
    assert_eq!(merge(sessions.clone(), None), sessions);
    assert!(merge(Vec::new(), Some(&report("One More Time"))).is_empty());
}

#[test]
fn a_report_never_lands_on_an_app_that_is_not_a_browser() {
    let spotify = session("Spotify.exe", SourceApp::Spotify, "One More Time", true);
    let merged = merge(vec![spotify.clone()], Some(&report("One More Time")));
    assert_eq!(merged, vec![spotify]);
}

#[test]
fn a_tab_the_browser_knows_only_by_its_page_title_still_gets_the_song() {
    let mut tab = chrome("▶︎ Shy Occult | Burial", true);
    tab.track.as_mut().unwrap().artist = "burial.bandcamp.com".into();
    let said = Report { artist: "Burial".into(), album: "Shy Occult".into(), ..report("Shy Occult") };
    let merged = merge(vec![tab], Some(&said));
    assert_eq!(merged[0].app, SourceApp::Browser("YouTube Music".into()));
    let track = merged[0].track.as_ref().unwrap();
    assert_eq!(track.title, "Shy Occult");
    assert_eq!(track.artist, "Burial");
    assert_eq!(track.album, "Shy Occult");
}

#[test]
fn a_tab_of_the_same_title_comes_before_one_that_only_holds_it() {
    let page = chrome("One More Time | Daft Punk", true);
    let edge = session("msedge.exe", SourceApp::Browser("Edge".into()), "One More Time", true);
    let merged = merge(vec![page, edge], Some(&report("One More Time")));
    assert_eq!(merged[0].app, SourceApp::Browser("Chrome".into()));
    assert_eq!(merged[0].track.as_ref().unwrap().title, "One More Time | Daft Punk");
    assert_eq!(merged[1].app, SourceApp::Browser("YouTube Music".into()));
}

#[test]
fn a_very_short_title_is_not_looked_for_inside_another() {
    let sessions = vec![chrome("Abba | Gold", true)];
    assert_eq!(merge(sessions.clone(), Some(&report("Ab"))), sessions);
}

#[test]
fn a_site_that_cannot_say_where_the_song_is_leaves_the_browsers_own_position() {
    let mut tab = chrome("One More Time", true);
    tab.position_ms = 7_000;
    tab.position_stamp_ms = Some(500);
    let unknown = Report { position_ms: None, ..report("One More Time") };
    let merged = merge(vec![tab], Some(&unknown));
    assert_eq!(merged[0].app, SourceApp::Browser("YouTube Music".into()));
    assert_eq!(merged[0].position_ms, 7_000);
    assert_eq!(merged[0].position_stamp_ms, Some(500));
}

#[test]
fn a_missing_position_is_read_as_unknown_not_as_the_start() {
    let text = r#"{"type":"now","site":"amazon-music","title":"T","artist":"A","position_ms":null,"playing":true}"#;
    let Some(Message::Now(read)) = parse(text.as_bytes(), 0) else {
        panic!("not read");
    };
    assert_eq!(read.position_ms, None);
}

// ---- Asking the site to search ----

#[test]
fn each_site_has_its_own_search_page() {
    assert_eq!(
        Site::YoutubeMusic.search_url("daft punk & more #1"),
        "https://music.youtube.com/search?q=daft%20punk%20%26%20more%20%231"
    );
    assert_eq!(Site::SoundCloud.search_url("a b"), "https://soundcloud.com/search?q=a%20b");
    assert_eq!(Site::AmazonMusic.search_url("a/b"), "https://music.amazon.com/search/a%2Fb");
    assert_eq!(Site::Bandcamp.search_url("a b"), "https://bandcamp.com/search?q=a%20b");
}

#[test]
fn a_search_request_names_the_site_and_carries_the_page_to_open() {
    let message: serde_json::Value =
        serde_json::from_str(&search_message(Site::SoundCloud, "a \"b\"")).unwrap();
    assert_eq!(message["type"], "open");
    assert_eq!(message["site"], "soundcloud");
    assert_eq!(message["url"], "https://soundcloud.com/search?q=a%20%22b%22");
}

// ---- Telling the browser where the host is ----

#[test]
fn the_hosts_description_names_it_and_lets_only_our_extension_start_it() {
    let manifest: serde_json::Value =
        serde_json::from_str(&host_manifest(r"C:\Program Files\iMusela\companion.exe")).unwrap();
    assert_eq!(manifest["name"], HOST_NAME);
    assert_eq!(manifest["type"], "stdio");
    assert_eq!(manifest["path"], r"C:\Program Files\iMusela\companion.exe");
    assert_eq!(
        manifest["allowed_origins"],
        serde_json::json!([format!("chrome-extension://{EXTENSION_ID}/")])
    );
    // The id is the one the key in the extension's manifest gives.
    let extension = include_str!("../../extension/manifest.json");
    assert!(extension.contains("\"key\""));
    assert_eq!(EXTENSION_ID.len(), 32);
}
