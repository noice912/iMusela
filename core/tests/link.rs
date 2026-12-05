use std::net::IpAddr;
use std::time::{Duration, Instant};

use app_core::link::{
    allowed_host, allowed_peer, code_from, nip_name, EVENTS, event_text, is_code, remember, route, session_from, Door, Places, Request,
    Route, MOST_CONNECTIONS, MOST_FROM_ONE, MOST_SESSIONS, SHUT_FOR, WRONG_CODES_ALLOWED,
};

const CODE: &str = "123456";
const SESSION: &str = "0123456789abcdef0123456789abcdef";

fn sessions() -> Vec<String> {
    vec![SESSION.to_string()]
}

fn get(path: &str, cookie: Option<&str>) -> Request {
    let cookie = cookie.map(|value| format!("Cookie: theme=dark; link={value}\r\n")).unwrap_or_default();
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
fn only_this_computers_own_names_are_answered() {
    let name = Some("DESKTOP-EXAMPLE");
    // The address the request came in on.
    let here = Some("10.0.0.20".parse::<IpAddr>().unwrap());
    for host in [
        "desktop-example.local:47920",
        "DESKTOP-EXAMPLE.local",
        // As the home router knows it.
        "desktop-example:47920",
        // A public name for an address on the home network.
        "10-0-0-20.nip.io:47920",
        "10-0-0-20.NIP.IO",
        "localhost:47920",
        "tv.localhost:47920",
        "10.0.0.20:47920",
        "192.168.1.5",
        "[::1]:47920",
        "[fe80::1]:47920",
    ] {
        assert!(allowed_host(host, name, here), "{host}");
    }
    for host in [
        "evil.example.com:47920",
        "desktop-example.local.evil.com",
        "other-pc.local:47920",
        "other-pc:47920",
        // nip.io names only for the address reached, and only that name itself.
        "8-8-8-8.nip.io:47920",
        "192-168-1-5.nip.io",
        "evil.10-0-0-20.nip.io:47920",
        "10-0-0-20.nip.io.evil.com",
        "10.0.0.20.nip.io",
        "10-0-0.nip.io",
        "8.8.8.8:47920",
        "localhost.evil.com",
        "[2001:4860::8888]:47920",
        "",
    ] {
        assert!(!allowed_host(host, name, here), "{host}");
    }
    assert!(!allowed_host("desktop-example.local", None, here));
    // A nip.io name only for the address the request came in on.
    assert!(!allowed_host("10-0-0-20.nip.io", name, None));
    assert!(!allowed_host("10-0-0-20.nip.io", name, Some("10.0.0.21".parse().unwrap())));
    assert!(allowed_host("10-0-0-21.nip.io", name, Some("10.0.0.21".parse().unwrap())));
}

#[test]
fn a_request_is_read() {
    let request = post("/api/call/player_state?x=1", SESSION);
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/api/call/player_state");
    assert_eq!(request.content_length(), 17);
    assert_eq!(request.cookie("link"), Some(SESSION));
    assert_eq!(request.header("CONTENT-LENGTH"), Some("17"));
    assert!(Request::parse("GET nothing HTTP/1.1\r\n").is_none());
    assert!(Request::parse("hello").is_none());
}

#[test]
fn the_code_lets_a_browser_in_and_a_wrong_one_is_counted() {
    assert_eq!(route(&get("/123456", None), CODE, &[]), Route::Enter);
    assert_eq!(route(&get("/123456/", None), CODE, &[]), Route::Enter);
    assert_eq!(route(&get("/654321", None), CODE, &[]), Route::WrongCode);
}

#[test]
fn without_a_session_nothing_is_given_and_a_wrong_one_is_counted() {
    let wrong = "ffffffffffffffffffffffffffffffff";
    for path in ["/", "/stage/index.html", "/api/events", "/assets/stage.js"] {
        assert_eq!(route(&get(path, None), CODE, &sessions()), Route::Refused, "{path}");
        assert_eq!(route(&get(path, Some(wrong)), CODE, &sessions()), Route::WrongSession, "{path}");
    }
    assert_eq!(route(&post("/api/call/player_state", "999999"), CODE, &sessions()), Route::WrongSession);
}

#[test]
fn the_code_itself_is_not_a_session() {
    assert_eq!(route(&get("/", Some(CODE)), CODE, &sessions()), Route::WrongSession);
    assert_eq!(route(&get("/", Some(CODE)), CODE, &[]), Route::WrongSession);
}

#[test]
fn let_in_the_page_its_files_and_its_questions_are_answered() {
    let s = sessions();
    assert_eq!(route(&get("/", Some(SESSION)), CODE, &s), Route::File("stage/index.html".into()));
    assert_eq!(route(&get("/assets/stage-1a2b.js", Some(SESSION)), CODE, &s), Route::File("assets/stage-1a2b.js".into()));
    assert_eq!(route(&get("/api/events", Some(SESSION)), CODE, &s), Route::Events);
    assert_eq!(route(&post("/api/call/player_command", SESSION), CODE, &s), Route::Call("player_command".into()));
}

#[test]
fn nothing_outside_the_pages_and_nothing_only_the_computer_does() {
    let s = sessions();
    for path in ["/../secret", "/assets/../../x", "/a//b", r"/assets\..\x"] {
        assert_eq!(route(&get(path, Some(SESSION)), CODE, &s), Route::Refused, "{path}");
    }
    for name in ["stage_close", "stage_cast", "player_typing", "welcome_startup", "player_shape", "nothing"] {
        assert_eq!(route(&post(&format!("/api/call/{name}"), SESSION), CODE, &s), Route::Refused, "{name}");
    }
}

#[test]
fn sessions_are_long_and_only_the_latest_few_are_kept() {
    let session = session_from([0xab; 16]);
    assert_eq!(session.len(), 32);
    assert!(session.bytes().all(|b| b.is_ascii_hexdigit()));
    let mut kept = Vec::new();
    for n in 0..MOST_SESSIONS as u8 + 3 {
        remember(&mut kept, session_from([n; 16]));
    }
    assert_eq!(kept.len(), MOST_SESSIONS);
    assert_eq!(kept.last(), Some(&session_from([MOST_SESSIONS as u8 + 2; 16])));
    assert!(!kept.contains(&session_from([0; 16])));
    remember(&mut kept, session_from([5; 16]));
    assert_eq!(kept.iter().filter(|s| **s == session_from([5; 16])).count(), 1);
}

#[test]
fn an_event_is_one_message() {
    assert_eq!(event_text("player:clock", "{\"playing\":true}"), "event: player:clock\ndata: {\"playing\":true}\n\n");
    assert_eq!(event_text("x", "a\nb"), "event: x\ndata: a b\n\n");
}

#[test]
fn guessing_shuts_the_door_for_a_while() {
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
fn one_device_cannot_take_every_place() {
    let mut places = Places::default();
    let greedy: IpAddr = "10.0.0.66".parse().unwrap();
    let tv: IpAddr = "10.0.0.248".parse().unwrap();
    let taken = (0..MOST_CONNECTIONS).filter(|_| places.take(greedy)).count();
    assert_eq!(taken, MOST_FROM_ONE);
    assert!(places.take(tv), "the TV still gets in");
    places.give(greedy);
    assert!(places.take(greedy), "a place given back can be taken again");
}

#[test]
fn a_device_is_known_by_its_network_not_each_address() {
    let mut places = Places::default();
    // One device can give itself any number of addresses in its /64.
    let taken = (0..MOST_CONNECTIONS as u16)
        .filter(|n| places.take(format!("fd12:3456:789a:1::{n:x}").parse().unwrap()))
        .count();
    assert_eq!(taken, MOST_FROM_ONE);
    assert!(places.take("fd12:3456:789a:2::1".parse().unwrap()), "another network is another device");
    // The same IPv4 address, written as IPv6, is the same device.
    let mut places = Places::default();
    for _ in 0..MOST_FROM_ONE {
        assert!(places.take("10.0.0.66".parse().unwrap()));
    }
    assert!(!places.take("::ffff:10.0.0.66".parse().unwrap()));
    places.give("::ffff:10.0.0.66".parse().unwrap());
    assert!(places.take("10.0.0.66".parse().unwrap()));
}

#[test]
fn there_are_only_so_many_places() {
    let mut places = Places::default();
    let mut taken = 0;
    for last in 1..=MOST_CONNECTIONS as u8 {
        for _ in 0..2 {
            taken += places.take(IpAddr::from([10, 0, 0, last])) as usize;
        }
    }
    assert_eq!(taken, MOST_CONNECTIONS);
    assert!(!places.take("10.0.0.200".parse().unwrap()));
    places.give(IpAddr::from([10, 0, 0, 1]));
    assert!(places.take("10.0.0.200".parse().unwrap()));
    // Giving back what was never taken changes nothing.
    places.give("10.0.0.201".parse().unwrap());
    assert!(!places.take("10.0.0.202".parse().unwrap()));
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

#[test]
fn the_tv_is_not_sent_the_beat() {
    // The page on a TV shows only the video and the lyrics: nothing there
    // moves with the beat, so it is not sent dozens of times a second.
    assert!(!EVENTS.contains(&"light:beat"));
    assert!(EVENTS.contains(&"lyrics:lines") && EVENTS.contains(&"player:clock"));
}

#[test]
fn a_home_address_has_a_public_name_the_tv_can_find() {
    // YouTube plays only in a page opened by a name, and a TV's browser may
    // not find name.local: nip.io answers any browser with the address in
    // the name itself.
    let at = |ip: &str| nip_name(ip.parse::<IpAddr>().unwrap());
    assert_eq!(at("10.0.0.20").as_deref(), Some("10-0-0-20.nip.io"));
    assert_eq!(at("192.168.1.5").as_deref(), Some("192-168-1-5.nip.io"));
    assert_eq!(at("8.8.8.8"), None);
    assert_eq!(at("127.0.0.1"), None);
    assert_eq!(at("fe80::1"), None);
}
