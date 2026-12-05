use app_core::catalog::spotify::{is_spotify_picture, songs_from_server};
use app_core::catalog::FoundSong;
use app_core::open::{is_the_song, may_open, spotify_track};

const ID: &str = "4cOdK2wGLETKBW3PvgPWqT";
const COVER: &str = "https://i.scdn.co/image/ab67616d00004851aaaa";

fn server_song(id: &str, title: &str, cover: &str) -> String {
    format!(r#"{{"id":"{id}","title":"{title}","artist":"Calvin Harris, Example","album":"18 Months","cover":"{cover}"}}"#)
}

#[test]
fn the_search_servers_songs_are_read_with_their_spotify_ids() {
    let body = format!(r#"{{"songs":[{}]}}"#, server_song(ID, "We'll Be Coming Back", COVER));
    assert_eq!(
        songs_from_server(&body),
        Some(vec![FoundSong {
            title: "We'll Be Coming Back".into(),
            artist: "Calvin Harris, Example".into(),
            album: "18 Months".into(),
            page: String::new(),
            cover_url: COVER.into(),
            spotify_id: Some(ID.into()),
            explicit: false,
        }])
    );
}

#[test]
fn a_song_without_a_plain_id_is_dropped_and_a_cover_from_elsewhere_is_not_shown() {
    let body = format!(
        r#"{{"songs":[{},{},{},{}]}}"#,
        server_song("spotify:track:x", "Bad", COVER),
        server_song("0123456789012345678901&", "Bad", COVER),
        server_song(ID, "", COVER),
        server_song(ID, "Good", "https://evil.example/i.scdn.co/image/x"),
    );
    let songs = songs_from_server(&body).unwrap();
    assert_eq!(songs.len(), 1);
    assert_eq!(songs[0].title, "Good");
    assert_eq!(songs[0].cover_url, "");
}

#[test]
fn at_most_ten_songs_are_taken() {
    let many: Vec<String> = (0..30).map(|_| server_song(ID, "Song", COVER)).collect();
    let songs = songs_from_server(&format!(r#"{{"songs":[{}]}}"#, many.join(","))).unwrap();
    assert_eq!(songs.len(), 10);
}

#[test]
fn an_answer_that_is_not_the_servers_is_not_songs() {
    assert_eq!(songs_from_server(""), None);
    assert_eq!(songs_from_server("<html>"), None);
    assert_eq!(songs_from_server(r#"{"error":"not set up"}"#), None);
    assert_eq!(songs_from_server(r#"{"songs":[]}"#), Some(vec![]));
}

#[test]
fn only_spotifys_picture_server_is_trusted() {
    assert!(is_spotify_picture(COVER));
    assert!(!is_spotify_picture("http://i.scdn.co/image/x"));
    assert!(!is_spotify_picture("https://i.scdn.co.evil.example/image/x"));
    assert!(!is_spotify_picture("https://i.scdn.co/image/x\"onerror=1"));
}

#[test]
fn a_spotify_song_is_opened_by_its_id() {
    assert_eq!(spotify_track(ID).as_deref(), Some("spotify:track:4cOdK2wGLETKBW3PvgPWqT"));
    assert_eq!(spotify_track("short"), None);
    assert_eq!(spotify_track("4cOdK2wGLETKBW3PvgPWq:"), None);
    assert!(may_open("spotify:track:4cOdK2wGLETKBW3PvgPWqT"));
    assert!(!may_open("spotify:track:4cOdK2wGLETKBW3PvgPWqT#0:01"));
    assert!(!may_open("spotify:track:4cOdK2wGLETKBW3PvgPWqT#evil"));
    assert!(!may_open("spotify:track:4cOdK2wGLETKBW3PvgPWqT:play"));
    assert!(!may_open("spotify:track:"));
}

#[test]
fn the_picked_song_is_known_however_the_player_writes_its_name() {
    let picked = "We'll Be Coming Back (feat. Example)";
    assert!(is_the_song(picked, "We'll Be Coming Back (feat. Example)"));
    assert!(is_the_song(picked, "We'll Be Coming Back - feat. Example"));
    assert!(is_the_song(picked, "WE'LL BE COMING BACK"));
    assert!(!is_the_song(picked, "Feel So Close"));
    assert!(!is_the_song(picked, ""));
    assert!(!is_the_song("", "Anything"));
}

#[test]
fn youtube_music_is_sent_to_the_songs_own_video() {
    use app_core::companion::watch_message;
    let message: serde_json::Value = serde_json::from_str(&watch_message("dQw4w9WgXcQ").unwrap()).unwrap();
    assert_eq!(
        message,
        serde_json::json!({ "type": "play", "site": "youtube-music", "url": "https://music.youtube.com/watch?v=dQw4w9WgXcQ" })
    );
    assert_eq!(watch_message("short"), None);
    assert_eq!(watch_message("dQw4w9WgXc&"), None);
}

#[test]
fn soundcloud_is_asked_for_tracks_and_to_play_the_first() {
    use app_core::companion::{play_first_message, Site};
    let message: serde_json::Value = serde_json::from_str(&play_first_message(Site::SoundCloud, "a b")).unwrap();
    assert_eq!(
        message,
        serde_json::json!({ "type": "open", "site": "soundcloud", "url": "https://soundcloud.com/search/sounds?q=a%20b", "first": true })
    );
    // Amazon has nothing to press yet: its search is opened, the user picks.
    let amazon: serde_json::Value = serde_json::from_str(&play_first_message(Site::AmazonMusic, "a")).unwrap();
    assert_eq!(amazon["url"], "https://music.amazon.com/search/a");
    // Bandcamp's search for tracks, where the user picks too.
    let bandcamp: serde_json::Value = serde_json::from_str(&play_first_message(Site::Bandcamp, "a b")).unwrap();
    assert_eq!(bandcamp["url"], "https://bandcamp.com/search?q=a%20b&item_type=t");
}

#[test]
fn a_songs_video_is_searched_for_by_its_names_alone() {
    assert_eq!(app_core::video::song_words("We'll Be Coming Back", " Calvin Harris "), "Calvin Harris We'll Be Coming Back");
}

/// Asks YouTube itself, so it is run by hand: `cargo test -p app-core --test exact_song -- --ignored`.
#[test]
#[ignore]
fn a_songs_video_is_found_on_youtube() {
    let id = app_core::video::song_video(&app_core::net::Web::new(), "One More Time", "Daft Punk").unwrap();
    let id = id.expect("a video");
    assert!(app_core::companion::watch_message(&id).is_some(), "{id}");
}

#[test]
fn spotifys_play_button_is_named_for_the_song_and_its_artists() {
    use app_core::open::play_button_name;
    assert_eq!(play_button_name("Ransom", "Lil Tecca"), "Play Ransom by Lil Tecca");
    assert_eq!(
        play_button_name(" Ransom (with Juice WRLD) - Remix ", "Lil Tecca, Juice WRLD"),
        "Play Ransom (with Juice WRLD) - Remix by Lil Tecca, Juice WRLD"
    );
}

/// Shows a stand-in window (minimised, so it takes no focus) with one button,
/// and presses it the way the app presses Spotify's. Run by hand:
/// `cargo test -p app-core --test exact_song -- --ignored`.
#[cfg(windows)]
#[test]
#[ignore]
fn a_button_is_pressed_in_another_programs_window_without_touching_anything() {
    use std::time::Duration;
    let pressed = std::env::temp_dir().join(format!("app-press-test-{}.txt", std::process::id()));
    let _ = std::fs::remove_file(&pressed);
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $f = New-Object Windows.Forms.Form; $f.Text = 'press test'; $f.ShowInTaskbar = $false; \
         $f.WindowState = 'Minimized'; \
         $b = New-Object Windows.Forms.Button; $b.Text = 'Play Stand-in Song by Test Artist'; $b.Width = 300; \
         $b.Add_Click({{ Set-Content -LiteralPath '{}' 'pressed'; $f.Close() }}); \
         $f.Controls.Add($b); $t = New-Object Windows.Forms.Timer; $t.Interval = 20000; \
         $t.Add_Tick({{ $f.Close() }}); $t.Start(); [void]$f.ShowDialog()",
        pressed.display()
    );
    let mut window = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", &script])
        .spawn()
        .unwrap();
    let found = app_core::open::press_button(
        "powershell.exe",
        &app_core::open::play_button_name("Stand-in Song", "Test Artist"),
        Duration::from_secs(10),
    );
    let _ = window.wait();
    assert_eq!(found, Ok(true));
    assert!(pressed.exists(), "the button's own action ran");
    let _ = std::fs::remove_file(&pressed);
    assert_eq!(
        app_core::open::press_button("powershell.exe", "Play Nothing by Nobody", Duration::from_millis(600)),
        Ok(false)
    );
}

#[test]
fn a_window_brought_up_by_a_link_is_put_back_as_it_was() {
    use app_core::open::{put_back, Shown};
    assert_eq!(put_back(Shown::Minimised, Shown::Open), Some(Shown::Minimised));
    assert_eq!(put_back(Shown::Hidden, Shown::Open), Some(Shown::Hidden));
    // Left alone: it was open, or it did not come up.
    assert_eq!(put_back(Shown::Open, Shown::Open), None);
    assert_eq!(put_back(Shown::Minimised, Shown::Minimised), None);
    assert_eq!(put_back(Shown::Hidden, Shown::Hidden), None);
    assert_eq!(put_back(Shown::Open, Shown::Minimised), None);
}

/// A stand-in window starts minimised, is brought up (without taking the
/// focus), and is minimised again. Run by hand:
/// `cargo test -p app-core --test exact_song -- --ignored`.
#[cfg(windows)]
#[test]
#[ignore]
fn a_minimised_window_that_came_up_is_minimised_again() {
    use std::time::{Duration, Instant};
    use windows::core::HSTRING;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, IsIconic, ShowWindow, SW_SHOWNOACTIVATE};
    let title = format!("put back test {}", std::process::id());
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $f = New-Object Windows.Forms.Form; $f.Text = '{title}'; $f.WindowState = 'Minimized'; \
         $t = New-Object Windows.Forms.Timer; $t.Interval = 8000; $t.Add_Tick({{ $f.Close() }}); $t.Start(); \
         [void]$f.ShowDialog()"
    );
    let mut stand_in = std::process::Command::new("powershell.exe").args(["-NoProfile", "-Command", &script]).spawn().unwrap();
    let until = Instant::now() + Duration::from_secs(5);
    let window = loop {
        if let Ok(window) = unsafe { FindWindowW(None, &HSTRING::from(&title)) } {
            if unsafe { IsIconic(window) }.as_bool() {
                break window;
            }
        }
        assert!(Instant::now() < until, "the stand-in window did not show up");
        std::thread::sleep(Duration::from_millis(100));
    };
    let noted = app_core::open::note_windows("powershell.exe");
    unsafe {
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
    }
    std::thread::sleep(Duration::from_millis(300));
    assert!(!unsafe { IsIconic(window) }.as_bool(), "the stand-in came up");
    app_core::open::put_windows_back(&noted);
    std::thread::sleep(Duration::from_millis(300));
    let minimised = unsafe { IsIconic(window) }.as_bool();
    let _ = stand_in.kill();
    let _ = stand_in.wait();
    assert!(minimised, "the stand-in is minimised again");
}

#[test]
fn the_focus_goes_back_to_the_game_only_if_spotify_took_it() {
    use app_core::open::{focus_back, FocusBack};
    // Spotify took it: the game comes back, restored if taking the focus minimised it.
    assert_eq!(focus_back(false, false, true), FocusBack::Focus);
    assert_eq!(focus_back(false, true, true), FocusBack::RestoreAndFocus);
    // Minimised before anything happened: brought to the front, not restored.
    assert_eq!(focus_back(true, true, true), FocusBack::Focus);
    // The user went somewhere else themselves: left alone.
    assert_eq!(focus_back(false, true, false), FocusBack::Leave);
    assert_eq!(focus_back(false, false, false), FocusBack::Leave);
}

#[test]
fn a_server_song_marked_explicit_is_read_as_explicit() {
    let marked = server_song(ID, "Loud", COVER).replacen('{', r#"{"explicit":true,"#, 1);
    let songs = songs_from_server(&format!(r#"{{"songs":[{marked}]}}"#)).unwrap();
    assert!(songs[0].explicit);
    let plain = songs_from_server(&format!(r#"{{"songs":[{}]}}"#, server_song(ID, "Soft", COVER))).unwrap();
    assert!(!plain[0].explicit);
}
