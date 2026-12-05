//! The big screen in a TV's own browser: the app serves the big screen's page
//! on the home network, and the TV opens it at `http://<this computer>:47920/<code>`.
//! The TV then draws the page at its own resolution and plays the music video
//! itself, instead of being sent a picture of the screen over the air.
//!
//! The six-digit code only pairs a TV: opening the address with it gives the
//! browser a session, 128 random bits kept in a cookie, and that is what
//! every later request is checked against. Wrong codes and wrong sessions
//! both count towards shutting the door for a minute.
//!
//! These are the parts that need no network: the code and sessions, who may
//! ask, reading a request and deciding what it is for. The server is in the
//! app (src-tauri/src/link.rs).

use std::net::IpAddr;
use std::time::{Duration, Instant};

/// The port the TV opens; fixed, so a bookmark on the TV keeps working.
pub const PORT: u16 = 47920;

/// The cookie that holds the browser's session.
pub const COOKIE: &str = "link";
/// The most sessions kept: one per TV or browser let in, the oldest
/// forgotten first.
pub const MOST_SESSIONS: usize = 8;

/// What the app tells the big screen's page; passed on to the TV as they happen.
pub const EVENTS: &[&str] = &[
    "light:palette",
    "light:playing",
    "light:calm",
    "lyrics:lines",
    "lyrics:clock",
    "player:song",
    "player:clock",
    "player:albums",
    "player:settings",
    "player:sources",
    "player:history",
];

/// What the page on the TV may ask of the app: what the big screen asks,
/// less what only makes sense on the computer (casting, closing, the
/// keyboard), which the page answers itself.
pub const COMMANDS: &[&str] = &[
    "light_state",
    "lyrics_state",
    "player_state",
    "player_command",
    "player_setting",
    "player_search",
    "player_open",
    "player_history",
    "player_resume",
    "stage_video",
    "stage_video_timeline",
];

/// A code of six digits, easy to type with a TV's remote, from any number.
pub fn code_from(number: u64) -> String {
    format!("{:06}", number % 1_000_000)
}

/// Whether `text` is a code: six digits.
pub fn is_code(text: &str) -> bool {
    text.len() == 6 && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// A session, from 16 random bytes: 32 hex digits.
pub fn session_from(bytes: [u8; 16]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Keeps a new session, forgetting the oldest beyond `MOST_SESSIONS`.
pub fn remember(sessions: &mut Vec<String>, session: String) {
    sessions.retain(|kept| *kept != session);
    sessions.push(session);
    let extra = sessions.len().saturating_sub(MOST_SESSIONS);
    sessions.drain(..extra);
}

/// Compares in the same time however much of the start matches, so a
/// session cannot be found out a letter at a time.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}

/// The public wildcard name service whose names hold the address they stand
/// for (10-0-0-20.nip.io is 10.0.0.20), so a browser that cannot find
/// name.local can still open the page by a name.
pub const NIP: &str = "nip.io";

/// The nip.io name for a home-network address (an IPv4 one, not this
/// computer's loopback): `10-0-0-20.nip.io`.
pub fn nip_name(address: IpAddr) -> Option<String> {
    match address {
        IpAddr::V4(v4) if allowed_peer(address) && !v4.is_loopback() => {
            let [a, b, c, d] = v4.octets();
            Some(format!("{a}-{b}-{c}-{d}.{NIP}"))
        }
        _ => None,
    }
}

/// Whether a request names a host this computer answers to: its own name on
/// the home network (`name.local`, or the bare name, as a home router may
/// know it), `localhost`, an address on the home network, or the nip.io name
/// of `reached_at`, the address the request came in on. Only that one: a
/// nip.io name is trusted to point where it says, so no other address's name
/// is answered to, should nip.io ever answer otherwise. Anything else (a website's own name pointed at this computer, to
/// reach it through a browser) is refused. `host` may carry a port.
pub fn allowed_host(host: &str, own_name: Option<&str>, reached_at: Option<IpAddr>) -> bool {
    let bare = if let Some(inside) = host.strip_prefix('[') {
        // [v6]:port
        inside.split(']').next().unwrap_or("")
    } else {
        host.rsplit_once(':').map_or(host, |(name, port)| if port.bytes().all(|b| b.is_ascii_digit()) { name } else { host })
    };
    let bare = bare.to_ascii_lowercase();
    if let Ok(ip) = bare.parse::<IpAddr>() {
        return allowed_peer(ip);
    }
    if bare.ends_with(&format!(".{NIP}")) {
        return reached_at.and_then(nip_name).is_some_and(|own| own == bare);
    }
    bare == "localhost"
        || bare.ends_with(".localhost")
        || own_name.is_some_and(|name| {
            let name = name.to_ascii_lowercase();
            bare == name || bare == format!("{name}.local")
        })
}

/// Whether `address` is on the home network (or this computer): only those
/// are answered, whatever the firewall allows.
pub fn allowed_peer(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local(),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return allowed_peer(IpAddr::V4(v4));
            }
            let first = v6.segments()[0];
            v6.is_loopback()
                // Unique local (fc00::/7) and link-local (fe80::/10).
                || (first & 0xfe00) == 0xfc00
                || (first & 0xffc0) == 0xfe80
        }
    }
}

/// A request's first line and headers.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub method: String,
    /// The path, without the query.
    pub path: String,
    headers: Vec<(String, String)>,
}

impl Request {
    /// Reads the head of a request (everything before the empty line).
    pub fn parse(head: &str) -> Option<Request> {
        let mut lines = head.split("\r\n");
        let mut first = lines.next()?.split(' ');
        let method = first.next()?.to_string();
        let target = first.next()?;
        if !first.next()?.starts_with("HTTP/1.") || !target.starts_with('/') {
            return None;
        }
        let path = target.split(['?', '#']).next().unwrap_or("/").to_string();
        let headers = lines
            .filter(|line| !line.is_empty())
            .filter_map(|line| line.split_once(':'))
            .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
            .collect();
        Some(Request { method, path, headers })
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        let name = name.to_ascii_lowercase();
        self.headers.iter().find(|(key, _)| *key == name).map(|(_, value)| value.as_str())
    }

    /// How long the body is; 0 when not said.
    pub fn content_length(&self) -> usize {
        self.header("content-length").and_then(|value| value.parse().ok()).unwrap_or(0)
    }

    pub fn cookie(&self, name: &str) -> Option<&str> {
        self.header("cookie")?
            .split(';')
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value)
    }
}

/// What a request is for.
#[derive(Debug, Clone, PartialEq)]
pub enum Route {
    /// The address with the code: the browser is let in, and sent to the page.
    Enter,
    /// The page listening for what happens.
    Events,
    /// The page asking the app something.
    Call(String),
    /// One of the page's files, by its path in the app's pages.
    File(String),
    /// A wrong code: counted, so codes cannot be guessed one after another.
    WrongCode,
    /// A session that is not one given out: counted like a wrong code.
    WrongSession,
    /// Not let in, or not something the page asks for.
    Refused,
}

/// Decides what `request` is for, given the code and the sessions given out.
pub fn route(request: &Request, code: &str, sessions: &[String]) -> Route {
    let path = request.path.trim_end_matches('/');
    let segment = path.trim_start_matches('/');
    if request.method == "GET" && is_code(segment) {
        return if same(segment, code) { Route::Enter } else { Route::WrongCode };
    }
    match request.cookie(COOKIE) {
        None => return Route::Refused,
        Some(given) if !sessions.iter().any(|session| same(session, given)) => return Route::WrongSession,
        Some(_) => {}
    }
    match (request.method.as_str(), path) {
        ("GET", "/api/events") => Route::Events,
        ("POST", _) => match path.strip_prefix("/api/call/") {
            Some(name) if COMMANDS.contains(&name) => Route::Call(name.to_string()),
            _ => Route::Refused,
        },
        ("GET", "") => Route::File("stage/index.html".to_string()),
        ("GET", _) => {
            let file = segment.to_string();
            let safe = !file.split('/').any(|part| part.is_empty() || part == "." || part == "..")
                && !file.contains('\\');
            if safe {
                Route::File(file)
            } else {
                Route::Refused
            }
        }
        _ => Route::Refused,
    }
}

/// One event for the page, as server-sent events write it.
pub fn event_text(name: &str, json: &str) -> String {
    // JSON never needs more than one line, but the format would be broken by one.
    let data = json.replace(['\r', '\n'], " ");
    format!("event: {name}\ndata: {data}\n\n")
}

/// The most connections at once: a TV needs a few, a browser up to six.
pub const MOST_CONNECTIONS: usize = 32;
/// The most from any one device, so one device cannot take every place
/// (before it has even been let in) and keep the TV out.
pub const MOST_FROM_ONE: usize = 12;

/// Which device an address belongs to: an IPv4 address is itself, however it
/// is written; an IPv6 device may take any address in its /64, so that is it.
fn device_of(address: IpAddr) -> IpAddr {
    match address {
        IpAddr::V4(_) => address,
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => IpAddr::V4(v4),
            None => {
                let s = v6.segments();
                IpAddr::from([s[0], s[1], s[2], s[3], 0, 0, 0, 0])
            }
        },
    }
}

/// The connections open now, by device.
#[derive(Debug, Default)]
pub struct Places {
    taken: Vec<(IpAddr, usize)>,
}

impl Places {
    pub const fn new() -> Places {
        Places { taken: Vec::new() }
    }

    /// Takes a place for a connection from `device`; false when there is none.
    pub fn take(&mut self, device: IpAddr) -> bool {
        let device = device_of(device);
        let total: usize = self.taken.iter().map(|(_, count)| count).sum();
        let index = self.taken.iter().position(|(ip, _)| *ip == device);
        let mine = index.map_or(0, |i| self.taken[i].1);
        if total >= MOST_CONNECTIONS || mine >= MOST_FROM_ONE {
            return false;
        }
        match index {
            Some(i) => self.taken[i].1 += 1,
            None => self.taken.push((device, 1)),
        }
        true
    }

    /// Gives back a place taken for `device`.
    pub fn give(&mut self, device: IpAddr) {
        let device = device_of(device);
        if let Some(i) = self.taken.iter().position(|(ip, _)| *ip == device) {
            self.taken[i].1 -= 1;
            if self.taken[i].1 == 0 {
                self.taken.swap_remove(i);
            }
        }
    }
}

/// Wrong codes allowed in a row before the door is shut for a while.
pub const WRONG_CODES_ALLOWED: usize = 8;
/// How long the door stays shut.
pub const SHUT_FOR: Duration = Duration::from_secs(60);

/// Counts wrong codes: after a few in a row, codes are not even looked at for
/// a minute, so six digits cannot be tried through.
#[derive(Debug, Default)]
pub struct Door {
    wrong: usize,
    shut_until: Option<Instant>,
}

impl Door {
    /// Whether codes are looked at, at `now`.
    pub fn open(&self, now: Instant) -> bool {
        self.shut_until.is_none_or(|until| now >= until)
    }

    pub fn wrong_code(&mut self, now: Instant) {
        if !self.open(now) {
            return;
        }
        self.wrong += 1;
        if self.wrong >= WRONG_CODES_ALLOWED {
            self.wrong = 0;
            self.shut_until = Some(now + SHUT_FOR);
        }
    }

    pub fn right_code(&mut self) {
        self.wrong = 0;
    }
}
