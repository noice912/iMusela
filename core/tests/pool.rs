use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;

use app_core::pool::{session_cookie, videos_from, Me, Pool, PoolError, SESSION_COOKIE};

/// A stand-in for the pool site: answers one request with `status` and
/// `body`, and hands back the request it was sent.
fn stand_in(status: &str, body: &str) -> (String, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = mpsc::channel();
    let answer = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    std::thread::spawn(move || {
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
        stream.write_all(answer.as_bytes()).unwrap();
        tx.send(String::from_utf8_lossy(&request).to_string()).unwrap();
    });
    (address, rx)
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
