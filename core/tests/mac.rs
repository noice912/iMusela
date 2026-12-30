//! What the Mac's own parts make of what the system and the players say.
//! Nothing here starts, asks or changes a real player.
#![cfg(target_os = "macos")]

use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use app_core::audio::macos::bundle_for;
use app_core::audio::{AudioTap, SystemAudioTap};
use app_core::companion::{self, Door, Listener, Report, Site};
use app_core::mac::{is_refusal, screens, script, tell_apart, Screen, Window, MUSIC, SPOTIFY};
use app_core::media::macos::{announced, answered, differ, picture, play_in_spotify, press};
use app_core::media::{source_app_from_id, Command, MediaControl, Session, SourceApp, SystemMediaControl, Track};
use app_core::power::macos::covered;
use app_core::startup::macos::{agent, enabled_in, set_in};

#[test]
fn a_players_answer_is_read_field_by_field() {
    let said = answered("1\u{1f}Karma Police\u{1f}Radiohead\u{1f}OK Computer\u{1f}264066\u{1f}12500\u{1f}https://i.scdn.co/image/ab").unwrap();
    assert!(said.playing);
    assert_eq!((said.title.as_str(), said.artist.as_str(), said.album.as_str()), ("Karma Police", "Radiohead", "OK Computer"));
    assert_eq!((said.duration_ms, said.position_ms), (Some(264_066), Some(12_500)));
    assert_eq!(said.cover_url, "https://i.scdn.co/image/ab");
}

#[test]
fn a_stopped_player_and_a_radio_stream_are_understood() {
    assert_eq!(answered(""), None);
    // A stream has no length.
    let said = answered("0\u{1f}Radio 6\u{1f}\u{1f}\u{1f}\u{1f}\u{1f}").unwrap();
    assert!(!said.playing);
    assert_eq!((said.duration_ms, said.position_ms), (None, None));
    assert_eq!(answered("1\u{1f}\u{1f}Nobody\u{1f}\u{1f}\u{1f}\u{1f}"), None);
}

#[test]
fn what_each_player_announces_is_read_without_asking_it() {
    let music = announced(r#"{"Name":"Aqua","Artist":"A","Album":"B","Player State":"Playing","Total Time":201000}"#).unwrap();
    assert!(music.playing);
    assert_eq!((music.duration_ms, music.position_ms), (Some(201_000), None));
    let spotify = announced(r#"{"Name":"Aqua","Player State":"Paused","Duration":201000,"Playback Position":12.5}"#).unwrap();
    assert!(!spotify.playing);
    assert_eq!((spotify.duration_ms, spotify.position_ms), (Some(201_000), Some(12_500)));
    assert_eq!(announced(r#"{"Player State":"Stopped"}"#), None);
    assert_eq!(announced("not json"), None);
}

#[test]
fn a_cover_comes_out_of_applescripts_way_of_writing_it() {
    assert_eq!(picture("«data tdtaFFD8ff00»"), Some(vec![0xff, 0xd8, 0xff, 0x00]));
    for wrong in ["", "«data tdta»", "«data tdtaFFD»", "«data tdtaZZ»", "missing value"] {
        assert_eq!(picture(wrong), None, "{wrong}");
    }
}

fn playing(position_ms: u64, stamp: u64) -> Session {
    Session {
        id: SPOTIFY.into(),
        app: SourceApp::Spotify,
        track: Some(Track { title: "T".into(), artist: "A".into(), album: "B".into(), duration_ms: Some(200_000), artwork: None }),
        playing: true,
        position_ms,
        position_stamp_ms: Some(stamp),
    }
}

#[test]
fn a_song_going_on_is_not_news_but_a_jump_a_pause_and_a_cover_are() {
    let told = [playing(10_000, 1_000)];
    assert!(!differ(&told, &[playing(15_100, 6_000)]));
    assert!(differ(&told, &[playing(60_000, 6_000)]));
    assert!(differ(&told, &[Session { playing: false, ..playing(15_000, 6_000) }]));
    let mut covered = playing(15_000, 6_000);
    covered.track.as_mut().unwrap().artwork = Some(vec![1]);
    assert!(differ(&told, &[covered]));
    assert!(differ(&told, &[]));
}

#[test]
fn both_players_are_known_by_their_bundle_ids() {
    assert_eq!(source_app_from_id(MUSIC), SourceApp::AppleMusic);
    assert_eq!(source_app_from_id(SPOTIFY), SourceApp::Spotify);
    assert_eq!(bundle_for(&SourceApp::Browser("Chrome".into()), "x").as_deref(), Some("com.google.Chrome"));
    // A site in some browser: which one is not known, so the whole Mac is heard.
    assert_eq!(bundle_for(&SourceApp::Browser("YouTube Music".into()), "x"), None);
}

#[test]
fn buttons_are_the_players_own_words_and_only_reach_the_two_players() {
    assert_eq!(press(Command::Toggle), "playpause");
    assert_eq!(press(Command::Seek(61_500)), "set player position to (61500 / 1000)");
    assert!(SystemMediaControl.send("com.apple.finder", Command::Play).is_err());
    assert!(SystemMediaControl.send("x\" to quit --", Command::Play).is_err());
    assert!(play_in_spotify("spotify:track:x\" & quit").is_err());
    assert!(play_in_spotify("https://example.com").is_err());
}

#[test]
fn a_script_gives_its_answer_and_a_refusal_is_recognised() {
    assert_eq!(script("return \"héllo\" & character id 31 & (1500 as integer)").unwrap(), "héllo\u{1f}1500");
    assert!(script("error \"no\" number 5").is_err());
    assert!(is_refusal("execution error: Not authorised to send Apple events to Music. (-1743)"));
    assert!(!is_refusal("execution error: Can't get current track. (-1728)"));
}

#[test]
fn a_long_answer_does_not_get_stuck() {
    let answer = script("set t to \"0123456789\"\nrepeat 16 times\nset t to t & t\nend repeat\nreturn t").unwrap();
    assert_eq!(answer.len(), 10 << 16);
}

fn screen(id: &str, x: f64, width: f64, height: f64) -> Screen {
    Screen { id: id.into(), x, y: 0.0, width, height }
}

fn window(pid: i32, layer: i32, x: f64, y: f64, width: f64, height: f64) -> Window {
    Window { pid, layer, x, y, width, height }
}

#[test]
fn only_a_window_over_a_whole_display_is_full_screen() {
    let screens = [screen("A", 0.0, 1512.0, 982.0), screen("B", 1512.0, 2560.0, 1440.0)];
    let bar = window(1, 24, 0.0, 0.0, 1512.0, 33.0);
    // As large as a window goes, under the menu bar.
    assert!(covered(&screens, &[bar, window(9, 0, 0.0, 33.0, 1512.0, 949.0)], 7).is_empty());
    // Full screen under a camera housing: the same place, no menu bar.
    assert_eq!(covered(&screens, &[window(9, 0, 0.0, 33.0, 1512.0, 949.0)], 7), ["A"]);
    // A video over the second display leaves the first alone.
    assert_eq!(covered(&screens, &[bar, window(9, 0, 1512.0, 0.0, 2560.0, 1440.0)], 7), ["B"]);
    // iMusela's own windows, and those of the system above them, do not count.
    assert!(covered(&screens, &[window(7, 0, 0.0, 0.0, 1512.0, 982.0), window(9, 25, 0.0, 0.0, 1512.0, 982.0)], 7).is_empty());
}

#[test]
fn two_displays_of_one_make_are_told_apart_from_left_to_right() {
    let mut screens = [screen("x", 100.0, 1.0, 1.0), screen("x", 0.0, 1.0, 1.0), screen("y", 5.0, 1.0, 1.0)];
    tell_apart(&mut screens);
    assert_eq!(screens.map(|s| s.id), ["x-2", "x", "y"]);
}

#[test]
fn this_macs_displays_have_ids_of_their_own() {
    let found = screens();
    let mut ids: Vec<_> = found.iter().map(|s| s.id.clone()).collect();
    ids.dedup();
    assert_eq!(ids.len(), found.len());
}

#[test]
fn opening_at_sign_in_is_one_file_that_names_this_program() {
    let home = tempfile::tempdir().unwrap();
    let exe = Path::new("/Applications/R&B <iMusela>.app/Contents/MacOS/app-name");
    assert!(!enabled_in(home.path(), exe));
    set_in(home.path(), exe, true).unwrap();
    assert!(enabled_in(home.path(), exe));
    assert!(!enabled_in(home.path(), Path::new("/elsewhere/app-name")));
    assert!(agent(exe).contains("R&amp;B &lt;iMusela&gt;"));
    let file = home.path().join("Library/LaunchAgents/dev.appname.desktop.plist");
    let lint = std::process::Command::new("/usr/bin/plutil").arg("-lint").arg(&file).status().unwrap();
    assert!(lint.success());
    set_in(home.path(), exe, false).unwrap();
    assert!(!file.exists());
    // Switching off twice is fine.
    set_in(home.path(), exe, false).unwrap();
}

#[test]
fn only_browsers_that_are_used_here_are_told_about_the_host() {
    let support = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(support.path().join("Google/Chrome")).unwrap();
    let manifest = support.path().join("ours/host.json");
    companion::macos::register_in(support.path(), Path::new("/A/companion"), &manifest).unwrap();
    let chrome = support.path().join("Google/Chrome/NativeMessagingHosts/dev.appname.companion.json");
    assert!(std::fs::read_to_string(&chrome).unwrap().contains("\"/A/companion\""));
    assert!(!support.path().join("Microsoft Edge").exists());
    companion::macos::unregister_in(support.path(), &manifest);
    assert!(!chrome.exists() && !manifest.exists());
}

#[test]
fn a_host_sleeps_until_the_app_comes_and_is_not_fooled_by_one_that_does_not_answer() {
    let channel = format!("test-{}-sleep", std::process::id());
    let door = Door::new(&channel, &std::env::current_exe().unwrap()).unwrap();
    let (tx, rx) = mpsc::channel();
    let waiter = std::thread::spawn(move || {
        door.wait();
        tx.send(()).unwrap();
        // As if it had not answered: only the app coming back counts.
        door.forget();
        door.wait();
        tx.send(()).unwrap();
    });
    assert!(rx.recv_timeout(Duration::from_millis(200)).is_err());
    let listener = Listener::serve(&channel).unwrap();
    rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(rx.recv_timeout(Duration::from_millis(200)).is_err());
    drop(listener);
    let _listener = Listener::serve(&channel).unwrap();
    rx.recv_timeout(Duration::from_secs(5)).unwrap();
    waiter.join().unwrap();
}

#[test]
fn a_site_in_the_browser_is_a_session_of_its_own() {
    let report = Report {
        site: Site::SoundCloud,
        title: "T".into(),
        artist: "A".into(),
        album: String::new(),
        duration_ms: Some(1000),
        position_ms: Some(10),
        playing: true,
        stamp_ms: 5,
    };
    let session = companion::standing(&report);
    assert_eq!(session.app, SourceApp::Browser("SoundCloud".into()));
    assert_eq!((session.position_ms, session.position_stamp_ms, session.playing), (10, Some(5), true));
    // A second fold of the same word changes nothing.
    assert_eq!(companion::merge(vec![session.clone()], Some(&report)), vec![session]);
}

#[test]
fn listening_starts_and_stops_cleanly_however_often() {
    let tap = SystemAudioTap::new();
    for _ in 0..3 {
        let (tx, _rx) = mpsc::channel();
        let rate = tap.start(None, tx).unwrap();
        assert!((8_000..=384_000).contains(&rate), "{rate}");
        tap.stop();
    }
    tap.stop();
}

#[test]
fn a_browsers_song_gets_its_buttons_through_the_extension() {
    use app_core::companion::{press_message, standing_site, Site, HOST_NAME};
    use app_core::media::Command;
    assert_eq!(standing_site(&format!("{HOST_NAME}.soundcloud")), Some(Site::SoundCloud));
    for other in ["com.apple.Music", HOST_NAME, "dev.appname.companion.", "dev.appname.companion.other"] {
        assert_eq!(standing_site(other), None, "{other}");
    }
    assert_eq!(press_message(Command::Next), r#"{"name":"next","position_ms":null,"type":"press"}"#);
    assert_eq!(press_message(Command::Seek(61_000)), r#"{"name":"seek","position_ms":61000,"type":"press"}"#);
}
