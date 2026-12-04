use std::net::IpAddr;
use std::time::{Duration, Instant};

use app_core::link::{
    allowed_peer, code_from, event_text, is_code, route, Door, Request, Route, SHUT_FOR, WRONG_CODES_ALLOWED,
};

fn get(path: &str, cookie: Option<&str>) -> Request {
    let cookie = cookie.map(|code| format!("Cookie: theme=dark; link={code}\r\n")).unwrap_or_default();
    Request::parse(&format!("GET {path} HTTP/1.1\r\nHost: 192.168.1.20:47920\r\n{cookie}")).unwrap()
}

fn post(path: &str, cookie: &str) -> Request {
    Request::parse(&format!("POST {path} HTTP/1.1\r\nCookie: link={cookie}\r\nContent-Length: 17\r\n")).unwrap()
}

#[test]
fn codes_are_six_digits() {
    assert_eq!(code_from(7), "000007");
    assert_eq!(code_from(123_456_789), "456789");
    assert!(is_code("004211"));
    assert!(!is_code("42111"));
    assert!(!is_code("4211a1"));
    assert!(!is_code("stage1"));
}

#[test]
fn only_the_home_network_is_answered() {
    for allowed in ["192.168.1.40", "10.0.0.248", "172.20.1.2", "127.0.0.1", "169.254.3.4", "::1", "fe80::1", "fd12::5", "::ffff:192.168.1.9"] {
        assert!(allowed_peer(allowed.parse::<IpAddr>().unwrap()), "{allowed}");
    }
    for refused in ["8.8.8.8", "172.32.0.1", "100.64.1.1", "2001:4860::8888", "::ffff:1.1.1.1"] {
        assert!(!allowed_peer(refused.parse::<IpAddr>().unwrap()), "{refused}");
    }
}

#[test]
fn a_request_is_read() {
    let request = post("/api/call/player_state?x=1", "123456");
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/api/call/player_state");
    assert_eq!(request.content_length(), 17);
    assert_eq!(request.cookie("link"), Some("123456"));
    assert_eq!(request.header("CONTENT-LENGTH"), Some("17"));
    assert!(Request::parse("GET nothing HTTP/1.1\r\n").is_none());
    assert!(Request::parse("hello").is_none());
}

#[test]
fn the_code_lets_a_browser_in_and_a_wrong_one_is_counted() {
    assert_eq!(route(&get("/123456", None), "123456"), Route::Enter);
    assert_eq!(route(&get("/123456/", None), "123456"), Route::Enter);
    assert_eq!(route(&get("/654321", None), "123456"), Route::WrongCode);
}

#[test]
fn without_the_code_nothing_is_given() {
    for path in ["/", "/stage/index.html", "/api/events", "/assets/stage.js"] {
        assert_eq!(route(&get(path, None), "123456"), Route::Refused, "{path}");
        assert_eq!(route(&get(path, Some("999999")), "123456"), Route::Refused, "{path}");
    }
    assert_eq!(route(&post("/api/call/player_state", "999999"), "123456"), Route::Refused);
}

#[test]
fn let_in_the_page_its_files_and_its_questions_are_answered() {
    let code = "123456";
    assert_eq!(route(&get("/", Some(code)), code), Route::File("stage/index.html".into()));
    assert_eq!(route(&get("/assets/stage-1a2b.js", Some(code)), code), Route::File("assets/stage-1a2b.js".into()));
    assert_eq!(route(&get("/api/events", Some(code)), code), Route::Events);
    assert_eq!(route(&post("/api/call/player_command", code), code), Route::Call("player_command".into()));
}

#[test]
fn nothing_outside_the_pages_and_nothing_only_the_computer_does() {
    let code = "123456";
    for path in ["/../secret", "/assets/../../x", "/a//b", r"/assets\..\x"] {
        assert_eq!(route(&get(path, Some(code)), code), Route::Refused, "{path}");
    }
    for name in ["stage_close", "stage_cast", "player_typing", "welcome_startup", "player_shape", "nothing"] {
        assert_eq!(route(&post(&format!("/api/call/{name}"), code), code), Route::Refused, "{name}");
    }
}

#[test]
fn an_event_is_one_message() {
    assert_eq!(event_text("player:clock", "{\"playing\":true}"), "event: player:clock\ndata: {\"playing\":true}\n\n");
    assert_eq!(event_text("x", "a\nb"), "event: x\ndata: a b\n\n");
}

#[test]
fn guessing_codes_shuts_the_door_for_a_while() {
    let start = Instant::now();
    let mut door = Door::default();
    for _ in 0..WRONG_CODES_ALLOWED - 1 {
        door.wrong_code(start);
    }
    assert!(door.open(start));
    door.wrong_code(start);
    assert!(!door.open(start));
    assert!(!door.open(start + SHUT_FOR - Duration::from_secs(1)));
    assert!(door.open(start + SHUT_FOR));
}

#[test]
fn the_right_code_forgets_the_wrong_ones() {
    let start = Instant::now();
    let mut door = Door::default();
    for _ in 0..WRONG_CODES_ALLOWED - 1 {
        door.wrong_code(start);
    }
    door.right_code();
    door.wrong_code(start);
    assert!(door.open(start));
}
