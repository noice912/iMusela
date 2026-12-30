//! What the Mac's own parts (`macos.rs`, beside each `windows.rs`) share: the
//! calls in `native/mac.m`, the system's notices, and asking another app
//! something through its scripting interface.

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, Once, OnceLock};
use std::time::{Duration, Instant};

pub const MUSIC: &str = "com.apple.Music";
pub const SPOTIFY: &str = "com.spotify.client";

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RawDisplay {
    vendor: u32,
    model: u32,
    serial: u32,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// A window on screen: whose it is, its layer (0 is an ordinary window) and
/// where it is, in points.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Window {
    pub pid: i32,
    pub layer: i32,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub(crate) type Samples = extern "C" fn(*mut c_void, *const f32, c_int);

extern "C" {
    fn im_pid(bundle: *const c_char) -> c_int;
    fn im_on_battery() -> bool;
    fn im_low_power() -> bool;
    fn im_24_hours() -> bool;
    fn im_displays(out: *mut RawDisplay, most: c_int) -> c_int;
    fn im_windows(out: *mut Window, most: c_int) -> c_int;
    fn im_watch(notice: extern "C" fn(c_int, *const c_char));
    pub(crate) fn im_tap_start(pid: c_int, samples: Samples, context: *mut c_void, rate: *mut f64, error: *mut c_int) -> *mut c_void;
    pub(crate) fn im_tap_stop(tap: *mut c_void);
    fn im_window_show(window: *mut c_void, kind: c_int);
    fn im_window_typing(window: *mut c_void, on: bool);
    fn im_window_hover(window: *mut c_void, label: *const c_char, tell: extern "C" fn(*const c_char, bool));
    fn im_dock_icon(png: *const u8, length: usize);
}

/// The process of the running app with this bundle id. Never starts it.
pub fn pid(bundle: &str) -> Option<u32> {
    let bundle = CString::new(bundle).ok()?;
    u32::try_from(unsafe { im_pid(bundle.as_ptr()) }).ok().filter(|pid| *pid > 0)
}

pub fn on_battery() -> bool {
    unsafe { im_on_battery() }
}

/// Low Power Mode, the Mac's Energy Saver.
pub fn low_power() -> bool {
    unsafe { im_low_power() }
}

pub fn uses_24_hours() -> bool {
    unsafe { im_24_hours() }
}

/// A display, in points from the main one's top left corner.
#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    /// The same each time this display is connected.
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Every display that shows a picture of its own.
pub fn screens() -> Vec<Screen> {
    let mut raw = [RawDisplay::default(); 32];
    let count = unsafe { im_displays(raw.as_mut_ptr(), raw.len() as c_int) }.max(0) as usize;
    let mut screens: Vec<Screen> = raw[..count]
        .iter()
        .map(|d| Screen {
            id: format!("mac-{:x}-{:x}-{:x}", d.vendor, d.model, d.serial),
            x: d.x,
            y: d.y,
            width: d.width,
            height: d.height,
        })
        .collect();
    tell_apart(&mut screens);
    screens
}

/// Two displays of one make may give the same numbers: the second, from the
/// left, gets a "-2" behind its id, and so on.
pub fn tell_apart(screens: &mut [Screen]) {
    let mut order: Vec<usize> = (0..screens.len()).collect();
    order.sort_by(|&a, &b| (screens[a].x, screens[a].y).partial_cmp(&(screens[b].x, screens[b].y)).unwrap_or(std::cmp::Ordering::Equal));
    let mut seen: Vec<(String, usize)> = Vec::new();
    for at in order {
        let id = screens[at].id.clone();
        match seen.iter_mut().find(|(known, _)| *known == id) {
            Some((_, times)) => {
                *times += 1;
                screens[at].id = format!("{id}-{times}");
            }
            None => seen.push((id, 1)),
        }
    }
}

/// The windows on screen, front to back.
pub fn windows() -> Vec<Window> {
    let mut found = vec![Window::default(); 512];
    let count = unsafe { im_windows(found.as_mut_ptr(), found.len() as c_int) }.max(0) as usize;
    found.truncate(count);
    found
}

/// Something the system told.
#[derive(Clone, Debug, PartialEq)]
pub enum Notice {
    /// The player with this bundle id said this about its song (JSON).
    Player(String, String),
    /// The app with this bundle id opened or closed.
    App(String),
    Woke,
    Power,
    /// Another app or Space is in front, or the displays changed.
    Front,
}

static LISTENERS: Mutex<Vec<Sender<Notice>>> = Mutex::new(Vec::new());

extern "C" fn notice(kind: c_int, text: *const c_char) {
    let text = unsafe { CStr::from_ptr(text) }.to_string_lossy();
    let notice = match kind {
        1 => match text.split_once('\n') {
            Some((bundle, said)) => Notice::Player(bundle.to_string(), said.to_string()),
            None => return,
        },
        2 => Notice::App(text.into_owned()),
        3 => Notice::Woke,
        4 => Notice::Power,
        _ => Notice::Front,
    };
    if let Ok(mut listeners) = LISTENERS.lock() {
        listeners.retain(|listener| listener.send(notice.clone()).is_ok());
    }
}

/// Sends every notice from now on to `tx`.
pub fn watch(tx: Sender<Notice>) {
    static ONCE: Once = Once::new();
    if let Ok(mut listeners) = LISTENERS.lock() {
        listeners.push(tx);
    }
    ONCE.call_once(|| unsafe { im_watch(notice) });
}

/// How a window sits among the others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// An app's ordinary window.
    Ordinary = 0,
    /// Over everything, on every Space.
    Over = 1,
    /// Behind the desktop icons.
    Desktop = 2,
    /// Under every other window.
    Under = 3,
}

/// Shows an `NSWindow` in its place without bringing the app to the front.
///
/// # Safety
/// `window` must be a live `NSWindow`, and this the main thread.
pub unsafe fn show_window(window: *mut c_void, place: Place) {
    im_window_show(window, place as c_int);
}

/// Gives an `NSWindow` the keyboard, or gives the keyboard back.
///
/// # Safety
/// As for [`show_window`].
pub unsafe fn window_typing(window: *mut c_void, on: bool) {
    im_window_typing(window, on);
}

type Hovered = Box<dyn Fn(&str, bool) + Send + Sync>;
static HOVERED: OnceLock<Hovered> = OnceLock::new();

extern "C" fn hovered(label: *const c_char, inside: bool) {
    if let Some(tell) = HOVERED.get() {
        tell(&unsafe { CStr::from_ptr(label) }.to_string_lossy(), inside);
    }
}

/// Calls `tell` with `label` when the mouse comes over an `NSWindow` (true)
/// and leaves it, whichever app is in front. The first `tell` given is used
/// for every window.
///
/// # Safety
/// As for [`show_window`].
pub unsafe fn window_hover(window: *mut c_void, label: &str, tell: impl Fn(&str, bool) + Send + Sync + 'static) {
    let Ok(label) = CString::new(label) else { return };
    HOVERED.get_or_init(|| Box::new(tell));
    im_window_hover(window, label.as_ptr(), hovered);
}

/// The picture in the Dock (a PNG); `None` puts the app's own back.
pub fn dock_icon(png: Option<&[u8]>) {
    unsafe {
        match png {
            Some(png) => im_dock_icon(png.as_ptr(), png.len()),
            None => im_dock_icon(std::ptr::null(), 0),
        }
    }
}

/// The user said no to iMusela controlling a player.
static REFUSED: AtomicBool = AtomicBool::new(false);

pub fn refused() -> bool {
    REFUSED.load(Ordering::Relaxed)
}

/// How long an app has to answer. The first question waits for the user's
/// answer to macOS's own, so it is generous.
const ANSWER_WITHIN: Duration = Duration::from_secs(60);

/// Runs an AppleScript and gives back what it says. Not for the main thread.
pub fn script(text: &str) -> Result<String, String> {
    let mut child = Command::new("/usr/bin/osascript")
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(text.as_bytes()).map_err(|error| error.to_string())?;
    }
    // Read on threads of their own: a cover is larger than a pipe holds.
    let read = |mut from: Box<dyn std::io::Read + Send>| {
        std::thread::spawn(move || {
            let mut all = Vec::new();
            let _ = from.read_to_end(&mut all);
            String::from_utf8_lossy(&all).trim_end_matches('\n').to_string()
        })
    };
    let said = child.stdout.take().map(|out| read(Box::new(out)));
    let wrong = child.stderr.take().map(|err| read(Box::new(err)));
    let until = Instant::now() + ANSWER_WITHIN;
    let status = loop {
        match child.try_wait().map_err(|error| error.to_string())? {
            Some(status) => break status,
            None if Instant::now() > until => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("the app did not answer".to_string());
            }
            None => std::thread::sleep(Duration::from_millis(5)),
        }
    };
    let text = |thread: Option<std::thread::JoinHandle<String>>| thread.and_then(|t| t.join().ok()).unwrap_or_default();
    if status.success() {
        REFUSED.store(false, Ordering::Relaxed);
        return Ok(text(said));
    }
    let wrong = text(wrong);
    if is_refusal(&wrong) {
        REFUSED.store(true, Ordering::Relaxed);
    }
    Err(wrong)
}

/// Whether osascript's complaint is that the user does not allow it.
pub fn is_refusal(complaint: &str) -> bool {
    complaint.contains("(-1743)")
}
