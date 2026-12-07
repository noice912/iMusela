use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;

use app_core::pool::{playlists_from, session_cookie, songs_from, videos_from, Library, Me, Playlist, Pool, PoolError, SESSION_COOKIE};

/// A stand-in for the pool site (or Spotify): answers one request after
/// another with `answers`, (status, body) each, and hands back each request.
fn stand_in_many(answers: Vec<(&'static str, String)>) -> (String, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for (status, body) in answers {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut buffer = [0u8; 4096];
            loop {
                let read = stream.read(&mut buffer).unwrap();
                request.extend_from_slice(&buffer[..read]);
                let text = String::from_utf8_lossy(&request);
                if let Some(end) = text.find("\r\n\r\n") {
                    let length = text[..end]
                        .lines()
                        .find_map(|line| line.to_lowercase().strip_prefix("content-length:").map(|n| n.trim().parse::<usize>().unwrap()))
                        .unwrap_or(0);
                    if request.len() >= end + 4 + length || read == 0 {
                        break;
                    }
                }
            }
            let answer = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(answer.as_bytes()).unwrap();
            tx.send(String::from_utf8_lossy(&request).to_string()).unwrap();
        }
    });
    (address, rx)
}

fn stand_in(status: &'static str, body: &str) -> (String, mpsc::Receiver<String>) {
    stand_in_many(vec![(status, body.to_string())])
}

const FOUND: &str = r#"{"videoId":"FGBhQbmPwH8","title":"Daft Punk - One More Time","channel":"Daft Punk","confident":true,
"alternatives":[{"videoId":"A2VpR8HahKc","title":"x","channel":"y"},{"videoId":"bad id","title":"x","channel":"y"},{"videoId":"FGBhQbmPwH8"}]}"#;

#[test]
fn the_sign_in_is_the_pools_session_cookie() {
    let cookies = vec![("sp_reserve".to_string(), "r".to_string()), (SESSION_COOKIE.to_string(), "abc123".to_string())];
    assert_eq!(session_cookie(cookies), Some("abc123".to_string()));
    assert_eq!(session_cookie(vec![(SESSION_COOKIE.to_string(), " ".to_string())]), None);
    assert_eq!(session_cookie(Vec::new()), None);
}

#[test]
fn the_pools_video_comes_first_then_its_backups() {
    assert_eq!(videos_from(FOUND), vec!["FGBhQbmPwH8", "A2VpR8HahKc"]);
    assert!(videos_from("not json").is_empty());
}

#[test]
fn videos_are_asked_for_with_the_sign_in() {
    let (site, request) = stand_in("200 OK", FOUND);
    let pool = Pool::new(&site, "abc123");
    let found = pool.videos("4cOdK2wGLETKBW3PvgPWqT", "One More Time", "Daft Punk", Some(320_357)).unwrap();
    assert_eq!(found, vec!["FGBhQbmPwH8", "A2VpR8HahKc"]);
    let request = request.recv().unwrap();
    let first = request.lines().next().unwrap();
    assert!(first.starts_with("GET /api/youtube?"), "{first}");
    assert!(first.contains("id=4cOdK2wGLETKBW3PvgPWqT"), "{first}");
    assert!(first.contains("title=One%20More%20Time") || first.contains("title=One+More+Time"), "{first}");
    assert!(first.contains("durationMs=320357"), "{first}");
    assert!(request.lines().any(|line| line.eq_ignore_ascii_case("cookie: sp_session=abc123")), "{request}");
}

#[test]
fn no_video_found_is_an_empty_list() {
    let (site, _) = stand_in("404 Not Found", r#"{"error":"No matching video was found on YouTube.","code":"no_results"}"#);
    assert_eq!(Pool::new(&site, "abc123").videos("id", "t", "a", None), Ok(Vec::new()));
}

#[test]
fn a_sign_in_the_pool_no_longer_knows_says_so() {
    let (site, _) = stand_in("401 Unauthorized", r#"{"error":"Not logged in."}"#);
    assert_eq!(Pool::new(&site, "old").videos("id", "t", "a", None), Err(PoolError::SignedOut));
}

#[test]
fn the_pool_says_who_is_signed_in() {
    let (site, request) = stand_in("200 OK", r#"{"identified":true,"loggedIn":true,"displayName":"Sam","avatarUrl":null,"product":"free"}"#);
    let me = Pool::new(&site, "abc123").me().unwrap();
    assert_eq!(me, Me { logged_in: true, display_name: Some("Sam".into()), product: Some("free".into()) });
    assert!(request.recv().unwrap().starts_with("GET /api/me "));
}

#[test]
fn a_video_that_would_not_play_is_reported() {
    let (site, request) = stand_in("200 OK", r#"{"ok":true}"#);
    Pool::new(&site, "abc123").report_bad("4cOdK2wGLETKBW3PvgPWqT", "FGBhQbmPwH8").unwrap();
    let request = request.recv().unwrap();
    assert!(request.starts_with("POST /api/youtube/bad "), "{request}");
    assert!(request.ends_with(r#"{"id":"4cOdK2wGLETKBW3PvgPWqT","videoId":"FGBhQbmPwH8"}"#), "{request}");
}

#[test]
fn signing_out_tells_the_pool() {
    let (site, request) = stand_in("200 OK", r#"{"ok":true}"#);
    Pool::new(&site, "abc123").sign_out().unwrap();
    assert!(request.recv().unwrap().starts_with("POST /api/logout "));
}

const PLAYLISTS: &str = r#"{"items":[
 {"id":"37i9dQZF1DXcBWIGoYBM5M","name":"Today's Top Hits","owner":{"display_name":"Spotify"},"items":{"total":50},"images":[{"url":"https://i.scdn.co/image/big","width":640},{"url":"https://i.scdn.co/image/small","width":60}]},
 null,
 {"id":"5ABHKGoOzxkaa28ttQV9sE","name":"Road trip","owner":{"display_name":"Sam"},"tracks":{"total":12},"images":null}
],"next":"https://api.spotify.com/v1/me/playlists?offset=50&limit=50"}"#;

#[test]
fn playlists_are_read_with_their_counts_by_either_name() {
    let (playlists, next) = playlists_from(PLAYLISTS);
    assert_eq!(
        playlists,
        vec![
            Playlist { id: "37i9dQZF1DXcBWIGoYBM5M".into(), name: "Today's Top Hits".into(), owner: "Spotify".into(), count: 50, cover: Some("https://i.scdn.co/image/big".into()) },
            Playlist { id: "5ABHKGoOzxkaa28ttQV9sE".into(), name: "Road trip".into(), owner: "Sam".into(), count: 12, cover: None },
        ]
    );
    assert_eq!(next.as_deref(), Some("https://api.spotify.com/v1/me/playlists?offset=50&limit=50"));
    assert_eq!(playlists_from("{}"), (Vec::new(), None));
}

const SONGS: &str = r#"{"total":4,"items":[
 {"item":{"id":"0DiWol3AO6WpXZgp0goxAV","name":"One More Time","duration_ms":320357,"is_local":false,"artists":[{"name":"Daft Punk"},{"name":"Romanthony"}],"album":{"name":"Discovery","images":[{"url":"https://i.scdn.co/image/disc"}]}}},
 {"track":{"id":"2tUBqZG2AbRi7Q0BIrVrEj","name":"Dreams","duration_ms":257800,"explicit":true,"artists":[{"name":"Fleetwood Mac"}],"album":{"name":"Rumours","images":[]}}},
 {"track":{"id":null,"name":"A file on my disk","is_local":true,"artists":[],"album":{"name":""}}},
 {"track":null}
]}"#;

#[test]
fn a_lists_songs_are_read_by_either_name_without_local_files() {
    let (songs, total) = songs_from(SONGS);
    assert_eq!(total, 4);
    assert_eq!(songs.len(), 2);
    assert_eq!(songs[0].song.title, "One More Time");
    assert_eq!(songs[0].song.artist, "Daft Punk, Romanthony");
    assert_eq!(songs[0].song.album, "Discovery");
    assert_eq!(songs[0].song.spotify_id.as_deref(), Some("0DiWol3AO6WpXZgp0goxAV"));
    assert_eq!(songs[0].song.duration_ms, Some(320_357));
    assert_eq!(songs[0].cover.as_deref(), Some("https://i.scdn.co/image/disc"));
    assert_eq!(songs[1].song.title, "Dreams");
    assert_eq!(songs[1].cover, None);
    assert!(!songs[0].explicit);
    assert!(songs[1].explicit);
}

#[test]
fn the_pool_gives_the_spotify_key() {
    let (site, request) = stand_in("200 OK", r#"{"accessToken":"BQ-token","expiresIn":3600,"displayName":"Sam","product":"free"}"#);
    assert_eq!(Pool::new(&site, "abc123").token(), Ok("BQ-token".to_string()));
    assert!(request.recv().unwrap().starts_with("GET /api/token "));
}

#[test]
fn a_playlists_songs_come_through_the_pool_and_the_older_call_when_refused() {
    let (site, requests) = stand_in_many(vec![
        ("403 Forbidden", r#"{"error":{"status":403,"message":"Forbidden"}}"#.to_string()),
        ("200 OK", SONGS.replace(r#""total":4"#, r#""total":2"#)),
    ]);
    let songs = Pool::new(&site, "abc123").playlist_songs("37i9dQZF1DXcBWIGoYBM5M").unwrap();
    assert_eq!(songs.len(), 2);
    let first = requests.recv().unwrap();
    let second = requests.recv().unwrap();
    assert!(first.starts_with("GET /api/spotify/proxy?url=https%3A%2F%2Fapi.spotify.com%2Fv1%2Fplaylists%2F37i9dQZF1DXcBWIGoYBM5M%2Fitems"), "{first}");
    assert!(second.starts_with("GET /api/spotify/proxy?url=https%3A%2F%2Fapi.spotify.com%2Fv1%2Fplaylists%2F37i9dQZF1DXcBWIGoYBM5M%2Ftracks"), "{second}");
}

#[test]
fn a_long_playlist_is_read_page_by_page() {
    let page = |at: usize| {
        let items: Vec<String> = (0..50)
            .map(|n| format!(r#"{{"item":{{"id":"id{}","name":"Song {}","artists":[{{"name":"A"}}],"album":{{"name":"B"}}}}}}"#, at + n, at + n))
            .collect();
        format!(r#"{{"total":60,"items":[{}]}}"#, items.join(","))
    };
    let (site, requests) = stand_in_many(vec![("200 OK", page(0)), ("200 OK", page(50))]);
    let songs = Pool::new(&site, "abc123").playlist_songs("p").unwrap();
    assert_eq!(songs.len(), 100);
    assert!(requests.recv().unwrap().contains("offset%3D0"));
    assert!(requests.recv().unwrap().contains("offset%3D50"));
}

#[test]
fn your_playlists_come_from_spotify_with_the_key_page_by_page() {
    let (spotify, requests) = stand_in_many(vec![
        ("200 OK", PLAYLISTS.to_string()),
        ("200 OK", r#"{"items":[{"id":"p3","name":"Late","owner":{"display_name":"Sam"},"items":{"total":3}}],"next":null}"#.to_string()),
    ]);
    // Spotify's "next" names Spotify's own address: it is asked at the one in use.
    let playlists = Library::at(&spotify, "BQ-token").playlists().unwrap();
    assert_eq!(playlists.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Today's Top Hits", "Road trip", "Late"]);
    let first = requests.recv().unwrap();
    assert!(first.starts_with("GET /me/playlists?limit=50 "), "{first}");
    assert!(first.lines().any(|line| line.eq_ignore_ascii_case("authorization: Bearer BQ-token")), "{first}");
    assert!(requests.recv().unwrap().starts_with("GET /me/playlists?offset=50&limit=50 "));
}

#[test]
fn liked_songs_come_from_spotify_with_the_key() {
    let (spotify, requests) = stand_in("200 OK", &SONGS.replace(r#""total":4"#, r#""total":2"#));
    let songs = Library::at(&spotify, "BQ-token").liked_songs().unwrap();
    assert_eq!(songs.len(), 2);
    assert!(requests.recv().unwrap().starts_with("GET /me/tracks?limit=50&offset=0 "));
}

#[test]
fn a_refused_key_says_so() {
    let (spotify, _) = stand_in("401 Unauthorized", r#"{"error":{"status":401}}"#);
    assert_eq!(Library::at(&spotify, "old").playlists(), Err(PoolError::SignedOut));
}

#[test]
fn the_key_never_follows_a_next_page_away_from_spotify() {
    let away = PLAYLISTS.replace("https://api.spotify.com/v1/me/playlists?offset=50&limit=50", "https://elsewhere.example/steal");
    let (spotify, _) = stand_in("200 OK", &away);
    assert_eq!(Library::at(&spotify, "BQ-token").playlists().unwrap().len(), 2);
}

#[test]
fn a_local_file_does_not_throw_the_pages_out() {
    let mut first: Vec<String> = (0..49)
        .map(|n| format!(r#"{{"item":{{"id":"id{n}","name":"Song {n}","artists":[{{"name":"A"}}],"album":{{"name":"B"}}}}}}"#))
        .collect();
    first.push(r#"{"item":{"id":null,"name":"On my disk","is_local":true,"artists":[],"album":{"name":""}}}"#.to_string());
    let second = r#"{"total":51,"items":[{"item":{"id":"last","name":"Last","artists":[{"name":"A"}],"album":{"name":"B"}}}]}"#;
    let (site, requests) = stand_in_many(vec![
        ("200 OK", format!(r#"{{"total":51,"items":[{}]}}"#, first.join(","))),
        ("200 OK", second.to_string()),
    ]);
    let songs = Pool::new(&site, "abc123").playlist_songs("p").unwrap();
    assert_eq!(songs.len(), 50);
    assert!(requests.recv().unwrap().contains("offset%3D0"));
    let second = requests.recv().unwrap();
    assert!(second.contains("offset%3D50"), "{second}");
}
