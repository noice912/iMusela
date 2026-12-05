//! The big screen in a TV's own browser (see `app_core::link`): while its
//! switch is on, the app answers on port 47920, on the home network only.
//! The TV is given the big screen's page, what the app tells the page as it
//! happens (server-sent events), and answers to what the page asks.
//!
//! Nothing here leaves the home network: the TV itself fetches the music
//! video from YouTube, as the big screen does.

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{IpAddr, TcpListener, TcpStream, UdpSocket},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex, OnceLock,
    },
    time::{Duration, Instant},
};

use app_core::link::{self, Door, Places, Request, Route, COOKIE, EVENTS, PORT};
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Listener, Manager};

use crate::{tray, SettingsState};

/// The page's own rules in the TV's browser: its files, its pictures, the
/// app's answers and the music video; nothing else.
const POLICY: &str = "default-src 'self'; img-src 'self' data: https://*.mzstatic.com https://i.scdn.co; \
                      connect-src 'self'; frame-src https://www.youtube-nocookie.com";
/// The most a question from the page may be.
const MOST_ASKED: usize = 64 * 1024;
/// A quiet line to a listening page this often, so a page that has gone is noticed.
const PING_EVERY: Duration = Duration::from_secs(15);
/// The most a request's head may be.
const MOST_HEAD: u64 = 16 * 1024;
/// How long a whole request (head and question) may take to arrive, however
/// slowly it is sent; and how long a connection may sit waiting for the next.
const REQUEST_WITHIN: Duration = Duration::from_secs(10);
/// The connections open now, by device (see `app_core::link::Places`).
static PLACES: Mutex<Places> = Mutex::new(Places::new());

/// How long an answer may take to be taken in: the page's largest file goes in
/// well under a second on a home network.
const ANSWER_WITHIN: Duration = Duration::from_secs(20);

/// A connection read or written against a deadline: each read or write waits
/// only as long as is left, so a request sent a byte at a time, or an answer
/// never taken in, cannot hold its place for long.
struct Timed {
    stream: TcpStream,
    until: Instant,
}

impl Timed {
    fn left(&self) -> std::io::Result<Duration> {
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        Ok(left)
    }

    fn within(&mut self, time: Duration) -> &mut Self {
        self.until = Instant::now() + time;
        self
    }
}

impl Read for Timed {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let left = self.left()?;
        self.stream.set_read_timeout(Some(left))?;
        self.stream.read(buf)
    }
}

impl Write for Timed {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let left = self.left()?;
        self.stream.set_write_timeout(Some(left))?;
        self.stream.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.stream.flush()
    }
}

/// How the link stands, for the tray.
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Off,
    /// Answering. The address to open on the TV, by this computer's name
    /// (YouTube plays its videos only in a page opened by a name), and by its
    /// number, for a TV that cannot find names (the music video then gives way
    /// to the cover).
    On { by_name: Option<String>, by_number: String },
    /// Switched on, but it could not start (the port taken, say).
    Failed(String),
}

struct Running {
    code: String,
    stop: Arc<AtomicBool>,
    status: Status,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);
/// The pages listening, each a line to its connection's thread.
static LISTENING: Mutex<Vec<mpsc::Sender<String>>> = Mutex::new(Vec::new());
static DOOR: Mutex<Option<Door>> = Mutex::new(None);
/// The app's events are heard once, for as long as the app runs.
static HEARING: OnceLock<()> = OnceLock::new();

/// Whether a TV may be showing the big screen: it needs the lyrics too.
pub fn serving() -> bool {
    RUNNING.lock().map(|running| running.as_ref().is_some_and(|r| matches!(r.status, Status::On { .. }))).unwrap_or(false)
}

/// Whether the big screen is showing anywhere: on a monitor, or able to be
/// on a TV. What it shows (the song, the lyrics, Continue Playing) is
/// followed even with their own windows switched off.
pub fn big_screen_anywhere() -> bool {
    crate::overlays::stage_showing() || serving()
}

pub fn status() -> Status {
    RUNNING.lock().ok().and_then(|running| running.as_ref().map(|r| r.status.clone())).unwrap_or(Status::Off)
}

/// Starts or stops answering, as the setting says. Called when the settings change.
pub fn sync(app: &AppHandle) {
    let (on, code) = app
        .state::<SettingsState>()
        .0
        .lock()
        .map(|settings| (settings.tv_link, settings.tv_link_code.clone()))
        .unwrap_or((false, None));
    let code = match (on, code) {
        (true, Some(code)) if link::is_code(&code) => Some(code),
        (true, _) => {
            // The first time: a code of its own, kept from then on.
            let Some(number) = random::<8>().map(u64::from_le_bytes) else {
                eprintln!("tv link: no random numbers to make a code with");
                return;
            };
            let code = link::code_from(number);
            tray::change_settings(app, |settings| settings.tv_link_code = Some(code.clone()));
            // change_settings calls back here, with the code saved.
            return;
        }
        (false, _) => None,
    };
    let mut running = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    match (code, running.as_ref()) {
        (Some(code), Some(now)) if now.code == code => {}
        (Some(code), _) => {
            if let Some(old) = running.take() {
                old.stop.store(true, Ordering::Relaxed);
            }
            hear(app);
            *running = Some(start(app, code));
            drop(running);
            tray::refresh(app);
        }
        (None, Some(_)) => {
            if let Some(old) = running.take() {
                old.stop.store(true, Ordering::Relaxed);
            }
            LISTENING.lock().map(|mut pages| pages.clear()).ok();
            drop(running);
            tray::refresh(app);
        }
        (None, None) => {}
    }
}

fn start(app: &AppHandle, code: String) -> Running {
    let stop = Arc::new(AtomicBool::new(false));
    // A test copy answers only this computer, so Windows does not ask about
    // its firewall on the screen of whoever is testing.
    #[cfg(debug_assertions)]
    let host = if std::env::var_os("APP_TEST_ID").is_some() { "127.0.0.1" } else { "0.0.0.0" };
    #[cfg(not(debug_assertions))]
    let host = "0.0.0.0";
    let status = match TcpListener::bind((host, PORT)).and_then(|listener| {
        listener.set_nonblocking(true)?;
        Ok(listener)
    }) {
        Ok(listener) => {
            let (app, mine, stop) = (app.clone(), code.clone(), stop.clone());
            let spawned = std::thread::Builder::new()
                .name("tv-link".into())
                .spawn(move || accept(&app, listener, &mine, &stop));
            match spawned {
                Ok(_) => Status::On { by_name: by_name(&code), by_number: by_number(&code) },
                Err(error) => Status::Failed(format!("could not start ({error})")),
            }
        }
        Err(error) => {
            eprintln!("tv link: could not listen on port {PORT}: {error}");
            Status::Failed(format!("port {PORT} is in use"))
        }
    };
    Running { code, stop, status }
}

/// This computer's name, as Windows announces it on the home network (name.local).
fn own_name() -> Option<String> {
    let name = std::env::var("COMPUTERNAME").ok()?.to_ascii_lowercase();
    let fits = !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    fits.then_some(name)
}

/// The address by this computer's name.
fn by_name(code: &str) -> Option<String> {
    own_name().map(|name| format!("http://{name}.local:{PORT}/{code}"))
}

/// The address by this computer's number on the home network.
fn by_number(code: &str) -> String {
    let here = home_address().map_or_else(|| "this-computer".to_string(), |ip| ip.to_string());
    format!("http://{here}:{PORT}/{code}")
}

/// This computer's address on the home network: the one its traffic would
/// leave from. Connecting a UDP socket sends nothing; it only picks the route.
fn home_address() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("10.255.255.254:9").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (link::allowed_peer(ip) && !ip.is_loopback()).then_some(ip)
}

/// Random bytes from the system's own secure source; `None` if it gives none.
fn random<const N: usize>() -> Option<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes)
}

/// Passes the app's events on to every listening page.
fn hear(app: &AppHandle) {
    HEARING.get_or_init(|| {
        for name in EVENTS {
            // When the beat was last passed on (see link::beat_for_tv).
            let beat_sent: Mutex<Option<Instant>> = Mutex::new(None);
            app.listen_any(*name, move |event| {
                let mut pages = LISTENING.lock().unwrap_or_else(|e| e.into_inner());
                if pages.is_empty() {
                    return;
                }
                if *name == "light:beat" {
                    let mut sent = beat_sent.lock().unwrap_or_else(|e| e.into_inner());
                    if !link::beat_for_tv(sent.map(|at| at.elapsed()), event.payload()) {
                        return;
                    }
                    *sent = Some(Instant::now());
                }
                let text = link::event_text(name, event.payload());
                pages.retain(|page| page.send(text.clone()).is_ok());
            });
        }
    });
}

fn accept(app: &AppHandle, listener: TcpListener, code: &str, stop: &AtomicBool) {
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, peer)) => {
                let device = peer.ip();
                if !link::allowed_peer(device) || !with_places(|places| places.take(device)) {
                    continue;
                }
                let (app, code) = (app.clone(), code.to_string());
                let spawned = std::thread::Builder::new()
                    .name("tv-link-page".into())
                    .spawn(move || {
                        if let Err(error) = answer(&app, stream, &code) {
                            #[cfg(debug_assertions)]
                            eprintln!("tv link: {error}");
                            let _ = error;
                        }
                        with_places(|places| places.give(device));
                    });
                if spawned.is_err() {
                    with_places(|places| places.give(device));
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(120));
            }
            Err(error) => {
                eprintln!("tv link: {error}");
                std::thread::sleep(Duration::from_millis(500));
            }
        }
    }
}

/// Answers the requests on one connection, one after another.
fn answer(app: &AppHandle, stream: TcpStream, code: &str) -> std::io::Result<()> {
    stream.set_nonblocking(false)?;
    let mut reader = BufReader::new(Timed { stream: stream.try_clone()?, until: Instant::now() });
    let mut timed_out = Timed { stream, until: Instant::now() };
    let name = own_name();
    loop {
        // The head and the question both within the time, from now.
        reader.get_mut().within(REQUEST_WITHIN);
        let Some(head) = read_head(&mut reader)? else {
            return Ok(());
        };
        // Each answer has its own time to be taken in, from when it is ready.
        let out = &mut timed_out;
        let Some(request) = Request::parse(&head) else {
            return send(out.within(ANSWER_WITHIN), 400, "text/plain", &[], b"Bad request");
        };
        // Only requests made to this computer by its own names, from its own
        // pages: not a website that has pointed a name of its own here.
        let host_ok = request.header("host").is_some_and(|host| link::allowed_host(host, name.as_deref()));
        let origin_ok = request.header("origin").is_none_or(|origin| {
            origin.split_once("://").is_some_and(|(_, host)| link::allowed_host(host, name.as_deref()))
        });
        if !host_ok || !origin_ok {
            return refused(out.within(ANSWER_WITHIN));
        }
        let mut body = vec![0; request.content_length().min(MOST_ASKED + 1)];
        if body.len() > MOST_ASKED {
            return send(out.within(ANSWER_WITHIN), 413, "text/plain", &[], b"Too much");
        }
        reader.read_exact(&mut body)?;
        if still_running(code).is_none() {
            return Ok(());
        }

        let sessions = app.state::<SettingsState>().0.lock().map(|s| s.tv_link_sessions.clone()).unwrap_or_default();
        let mut route = link::route(&request, code, &sessions);
        let door_open = with_door(|door| door.open(Instant::now()));
        if matches!(route, Route::Enter | Route::WrongCode | Route::WrongSession) && !door_open {
            route = Route::Refused;
        }
        match route {
            Route::Enter => {
                with_door(Door::right_code);
                let Some(session) = random::<16>().map(link::session_from) else {
                    return refused(out.within(ANSWER_WITHIN));
                };
                let kept = session.clone();
                tray::change_settings(app, |settings| link::remember(&mut settings.tv_link_sessions, kept));
                let cookie = format!("{COOKIE}={session}; Path=/; HttpOnly; SameSite=Strict; Max-Age=31536000");
                let headers = [("Location", "/"), ("Set-Cookie", cookie.as_str())];
                send(out.within(ANSWER_WITHIN), 303, "text/plain", &headers, b"")?;
            }
            // Not let in: answered, and the connection closed, so it cannot be
            // kept open by asking again and again.
            Route::WrongCode | Route::WrongSession => {
                with_door(|door| door.wrong_code(Instant::now()));
                return refused(out.within(ANSWER_WITHIN));
            }
            Route::Refused => return refused(out.within(ANSWER_WITHIN)),
            Route::Events => return listen(out, code),
            Route::Call(name) => {
                let args: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
                match call(app, &name, &args) {
                    Some(answer) => {
                        send(out.within(ANSWER_WITHIN), 200, "application/json", &[], answer.to_string().as_bytes())?;
                    }
                    None => send(out.within(ANSWER_WITHIN), 400, "text/plain", &[], b"Bad question")?,
                }
            }
            Route::File(path) => file(app, out.within(ANSWER_WITHIN), &path)?,
        }
    }
}

fn still_running(code: &str) -> Option<()> {
    let running = RUNNING.lock().ok()?;
    (running.as_ref()?.code == code).then_some(())
}

fn with_places<T>(use_places: impl FnOnce(&mut Places) -> T) -> T {
    use_places(&mut PLACES.lock().unwrap_or_else(|e| e.into_inner()))
}

fn with_door<T>(use_door: impl FnOnce(&mut Door) -> T) -> T {
    let mut door = DOOR.lock().unwrap_or_else(|e| e.into_inner());
    use_door(door.get_or_insert_with(Door::default))
}

/// Everything up to the empty line; `None` when the other side has gone, or
/// sends too much, or takes too long (the reader's own deadline, `Timed`).
fn read_head(reader: &mut impl BufRead) -> std::io::Result<Option<String>> {
    let mut head = String::new();
    loop {
        let left = MOST_HEAD.saturating_sub(head.len() as u64);
        if left == 0 {
            return Ok(None);
        }
        let mut line = String::new();
        // Never more than is left, however long a line is.
        match reader.by_ref().take(left).read_line(&mut line) {
            Ok(0) => return Ok(None),
            Ok(_) => {}
            Err(error) if matches!(error.kind(), std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock) => {
                return Ok(None);
            }
            Err(error) => return Err(error),
        }
        if !line.ends_with('\n') {
            // Cut off at the limit.
            return Ok(None);
        }
        if line == "\r\n" || line == "\n" {
            if head.is_empty() {
                continue;
            }
            return Ok(Some(head));
        }
        head.push_str(&line);
    }
}

fn send(out: &mut impl Write, status: u16, kind: &str, headers: &[(&str, &str)], body: &[u8]) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        303 => "See Other",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        413 => "Payload Too Large",
        _ => "Error",
    };
    let mut head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
         X-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\n",
        body.len()
    );
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    out.write_all(head.as_bytes())?;
    out.write_all(body)?;
    out.flush()
}

fn refused(out: &mut impl Write) -> std::io::Result<()> {
    let page = "<!doctype html><meta charset=utf-8><title>App Name</title>\
        <body style=\"background:#0d0e11;color:#eee;font:28px system-ui;display:grid;place-items:center;height:96vh;margin:0\">\
        <p>Open the address shown in App Name's menu, by the clock on the computer.</p>";
    send(out, 403, "text/html; charset=utf-8", &[("Connection", "close")], page.as_bytes())
}

/// One of the page's files, from those built into the app.
fn file(app: &AppHandle, out: &mut impl Write, path: &str) -> std::io::Result<()> {
    let resolver = app.asset_resolver();
    let found = resolver
        .get(format!("/{path}"))
        .or_else(|| (!path.contains('.')).then(|| resolver.get(format!("/{path}/index.html"))).flatten());
    let Some(asset) = found else {
        return send(out, 404, "text/plain", &[], b"Not found");
    };
    let kind = asset.mime_type().to_string();
    if kind.starts_with("text/html") {
        send(out, 200, &kind, &[("Content-Security-Policy", POLICY)], asset.bytes())
    } else {
        send(out, 200, &kind, &[], asset.bytes())
    }
}

/// Keeps the connection open and writes the app's events to it as they come.
fn listen(out: &mut Timed, code: &str) -> std::io::Result<()> {
    out.within(ANSWER_WITHIN).write_all(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: keep-alive\r\n\r\n: hello\n\n",
    )?;
    out.flush()?;
    let (tx, rx) = mpsc::channel::<String>();
    LISTENING.lock().unwrap_or_else(|e| e.into_inner()).push(tx);
    loop {
        let text = match rx.recv_timeout(PING_EVERY) {
            Ok(text) => text,
            Err(mpsc::RecvTimeoutError::Timeout) => ": ping\n\n".to_string(),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
        };
        if still_running(code).is_none() {
            return Ok(());
        }
        // Each event within its own time: a page that stops taking them in
        // is let go.
        out.within(ANSWER_WITHIN).write_all(text.as_bytes())?;
        out.flush()?;
    }
}

fn to_json<T: Serialize>(value: T) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}

/// Asks the app what the page asked, as the big screen's own window would.
fn call(app: &AppHandle, name: &str, args: &Value) -> Option<Value> {
    let text = |key: &str| args.get(key).and_then(Value::as_str).map(str::to_string);
    let index = |key: &str| args.get(key).and_then(Value::as_u64).map(|n| n as usize);
    Some(match name {
        "light_state" => to_json(crate::feed::light_state(app.state())),
        "lyrics_state" => to_json(crate::lyrics::lyrics_state(app.clone(), app.state())),
        "player_state" => to_json(crate::player::player_state(app.clone(), app.state())),
        "player_command" => {
            let position = args.get("positionMs").and_then(Value::as_u64);
            crate::player::player_command(app.clone(), text("name")?, position);
            Value::Null
        }
        "player_setting" => {
            let on = args.get("on").and_then(Value::as_bool)?;
            crate::player::player_setting(app.clone(), text("name")?, on);
            Value::Null
        }
        "player_search" => to_json(crate::search::player_search(app.clone(), app.state(), text("text")?)),
        "player_open" => to_json(crate::search::player_open(app.clone(), app.state(), index("index")?)),
        "player_history" => to_json(crate::search::player_history(app.state())),
        "player_resume" => to_json(crate::search::player_resume(app.clone(), app.state(), index("index")?)),
        "stage_video" => to_json(crate::stage::stage_video(text("title")?, text("artist")?)),
        "stage_video_timeline" => to_json(crate::stage::stage_video_timeline(text("id")?)),
        _ => return None,
    })
}
