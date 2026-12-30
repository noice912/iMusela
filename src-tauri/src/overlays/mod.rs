//! Opens, moves and closes the big screen, the wallpaper, the lyrics window and
//! the player so they match what `app_core::displays` says should exist. (The
//! light around the screen is drawn by the big screen itself.)

use std::sync::Mutex;

use std::sync::atomic::{AtomicBool, Ordering};

use app_core::displays::{
    lyrics_display, player_display, reconcile_wanted, stage_display, stage_window_display,
    stage_window_place, Display, WindowAction,
};
use app_core::settings::WindowPlace;
use app_core::power::showing;
use crate::ForThisSystem as _;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::{lyrics, now_ms, player, power_facts, wallpaper, MediaState, SettingsState, Wake, Waker};

#[cfg(windows)]
mod windows;
#[cfg(target_os = "macos")]
mod macos;

/// One sort of window that sits over the desktop.
struct Kind {
    name: &'static str,
    page: &'static str,
    label_prefix: &'static str,
    /// Stop one pixel short of the bottom. A window that covers a whole
    /// display would otherwise be treated by Windows as a full-screen app.
    one_short: bool,
    /// Whether the mouse can use it. The others let every click through.
    takes_clicks: bool,
    /// Sits behind the desktop icons instead of over everything.
    behind_icons: bool,
    /// An ordinary opaque window filling the display (full screen over a
    /// whole monitor), kept under every other window.
    full: bool,
}

const LYRICS: Kind = Kind {
    name: "lyrics",
    page: "lyrics/index.html",
    label_prefix: "lyrics-",
    // It covers the free part of the display, so the lines can be put
    // anywhere on it; with the taskbar hidden that is the whole display.
    one_short: true,
    takes_clicks: false,
    behind_icons: false,
    full: false,
};
const PLAYER: Kind = Kind {
    name: "player",
    page: "player/index.html",
    label_prefix: "player-",
    one_short: false,
    takes_clicks: true,
    behind_icons: false,
    full: false,
};
const WALLPAPER: Kind = Kind {
    name: "wallpaper",
    page: "wallpaper/index.html",
    label_prefix: "wallpaper-",
    one_short: false,
    takes_clicks: false,
    behind_icons: true,
    full: false,
};
const STAGE: Kind = Kind {
    name: "big screen",
    page: "stage/index.html",
    label_prefix: "stage-",
    one_short: false,
    takes_clicks: true,
    behind_icons: false,
    full: true,
};

/// The big screen in a window of its own, over the only monitor: an app's
/// window like any other, with a title bar, moved and sized by the user.
const STAGE_WINDOW: Kind = Kind {
    name: "big screen's window",
    page: "stage/index.html",
    label_prefix: "stagewindow-",
    one_short: false,
    takes_clicks: true,
    behind_icons: false,
    full: false,
};
/// The smallest the big screen's window may be made, in logical pixels.
const STAGE_WINDOW_SMALLEST: (f64, f64) = (900.0, 560.0);

/// Whether the big screen is open: it needs the lyrics even with their own window off.
static STAGE_SHOWING: AtomicBool = AtomicBool::new(false);

pub fn stage_showing() -> bool {
    STAGE_SHOWING.load(Ordering::Relaxed)
}

/// The windows that are open right now.
#[derive(Default)]
pub struct Overlays(Mutex<Open>);

#[derive(Default)]
struct Open {
    /// The part of a display the lyrics window covers; one at most.
    lyrics: Vec<Display>,
    /// The part of a display the player covers; one at most.
    player: Vec<Display>,
    /// Whether the player's window was last made glass; `None` without a window.
    player_glass: Option<bool>,
    /// The displays that have a wallpaper.
    wallpapers: Vec<Display>,
    /// The display the big screen fills; one at most.
    stage: Vec<Display>,
    /// The free part of the display the big screen's window is on; one at most.
    stage_window: Vec<Display>,
}

/// What the display is known by, here and in the settings.
#[cfg(not(target_os = "macos"))]
pub fn monitor_id(monitor: &tauri::Monitor) -> Option<String> {
    monitor.name().cloned()
}

/// On a Mac the window library gives two displays of one make the same name,
/// so the system is asked, by where the display is.
#[cfg(target_os = "macos")]
pub fn monitor_id(monitor: &tauri::Monitor) -> Option<String> {
    let at = monitor.position().to_logical::<f64>(monitor.scale_factor());
    app_core::mac::screens()
        .into_iter()
        .find(|screen| (screen.x - at.x).abs() < 1.0 && (screen.y - at.y).abs() < 1.0)
        .map(|screen| screen.id)
}

/// Every connected display, in the system's order.
pub fn connected_displays(app: &AppHandle) -> Vec<Display> {
    let monitors = app.available_monitors().unwrap_or_default();
    // A debug build can be told to see only the main monitor, to try what a
    // laptop does on a desk with two.
    #[cfg(debug_assertions)]
    let monitors: Vec<_> = if std::env::var_os("APP_ONE_MONITOR").is_some() {
        let main = app.primary_monitor().ok().flatten().and_then(|monitor| monitor_id(&monitor));
        monitors.into_iter().filter(|monitor| monitor_id(monitor) == main).collect()
    } else {
        monitors
    };
    monitors
        .iter()
        .enumerate()
        .map(|(index, monitor)| Display {
            id: monitor_id(monitor).unwrap_or_else(|| format!("display-{index}")),
            x: monitor.position().x,
            y: monitor.position().y,
            width: monitor.size().width,
            height: monitor.size().height,
            scale: monitor.scale_factor(),
        })
        .collect()
}

/// Brings the big screen and the other windows in line with the displays,
/// the settings, whether music is playing (or stopped less than ten seconds
/// ago), whether there are lyrics and whether something full screen is in
/// front. Safe to call from any thread, as often as needed.
pub fn sync(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || sync_now(&handle));
}

fn sync_now(app: &AppHandle) {
    let (active, has_song) = app
        .state::<MediaState>()
        .0
        .lock()
        .map(|state| (state.is_active(now_ms(app)), state.current().is_some()))
        .unwrap_or_default();
    let Ok(settings) = app.state::<SettingsState>().0.lock().map(|s| s.clone()) else {
        return;
    };
    let overlays = app.state::<Overlays>();
    // Opening a window can raise events that ask for another sync; that one can wait.
    let Ok(mut open) = overlays.0.try_lock() else {
        return;
    };

    // A display with something full screen in front gets no light and no
    // lyrics, as if it were not there.
    let connected = connected_displays(app);
    let displays = showing(&connected, &power_facts(app), &settings);

    // The big screen stays while it is switched on, playing or not: it is the clock then.
    let main = app.primary_monitor().ok().flatten().and_then(|monitor| monitor_id(&monitor));
    let tv = crate::cast::tv_id();
    // On the only monitor it leaves the taskbar free, for the user's other apps
    // (on a Mac on any: the menu bar is on every display).
    let stage = stage_display(&connected, &settings, main.as_deref(), tv.as_deref())
        .map(|display| if cfg!(target_os = "macos") || Some(&display.id) == main.as_ref() { free_part(app, display) } else { display });
    // Or it is in a window there, wherever the user puts it.
    let windowed = stage_window_display(&connected, &settings, main.as_deref(), tv.as_deref()).map(|display| free_part(app, display));
    let stage_id = stage.as_ref().or(windowed.as_ref()).map(|d| d.id.clone());
    let actions = reconcile_wanted(&stage.into_iter().collect::<Vec<_>>(), &open.stage);
    apply(app, &STAGE, actions, &mut open.stage);
    let actions = reconcile_wanted(&windowed.into_iter().collect::<Vec<_>>(), &open.stage_window);
    apply_stage_window(app, settings.stage_window_place.as_ref(), actions, &mut open.stage_window);
    let showing_now = !open.stage.is_empty() || !open.stage_window.is_empty();
    if STAGE_SHOWING.swap(showing_now, Ordering::Relaxed) != showing_now {
        // The lyrics are wanted, or not, from now on.
        if let Ok(waker) = app.state::<Waker>().0.lock() {
            let _ = waker.send(Wake::Look);
        }
    }
    let not_stage = |display: &Display| Some(&display.id) != stage_id.as_ref();
    // The big screen has the lyrics and the player itself: while it shows,
    // their own windows go, on every monitor, leaving no words on the main one.
    let no_stage = |_: &Display| stage_id.is_none();

    // Behind the icons, on every display with nothing full screen in front:
    // there it would only be drawn for nobody to see.
    let wanted: Vec<Display> =
        app_core::wallpaper::wallpaper_displays(&displays, &settings, wallpaper::has_cover(app), active)
            .into_iter()
            .filter(not_stage)
            .collect();
    let actions = reconcile_wanted(&wanted, &open.wallpapers);
    apply(app, &WALLPAPER, actions, &mut open.wallpapers);

    let (has_lines, waiting) = lyrics::status(app);
    // An open window stays through the short wait for the next song's lyrics,
    // so it is not closed and opened again at every change of song.
    let has_lyrics = has_lines || (waiting && !open.lyrics.is_empty());
    let wanted: Vec<Display> =
        lyrics_display(&connected, &settings, main.as_deref(), has_lyrics, active)
            .filter(|chosen| displays.iter().any(|display| display.id == chosen.id))
            .filter(no_stage)
            .map(|chosen| free_part(app, chosen))
            .into_iter()
            .collect();
    let lyrics = reconcile_wanted(&wanted, &open.lyrics);
    apply(app, &LYRICS, lyrics, &mut open.lyrics);

    // The player sits on the lyrics' display, in the shape its page asked for.
    let wanted: Vec<Display> =
        player_display(&connected, &settings, main.as_deref(), has_song, active)
            .filter(|chosen| displays.iter().any(|display| display.id == chosen.id))
            .filter(no_stage)
            .map(|chosen| app_core::player::place(player::shape(app), &free_part(app, chosen)))
            .into_iter()
            .collect();
    let actions = reconcile_wanted(&wanted, &open.player);
    apply(app, &PLAYER, actions, &mut open.player);
    dress_player(app, &settings, &mut open);
}

/// Lets the player's window take the keyboard (for its search field), or
/// makes it leave the keyboard alone again. Safe to call from any thread.
pub fn set_typing(app: &AppHandle, on: bool) {
    // A debug build can be told to leave the keyboard alone, so a test never
    // takes it from someone who is typing.
    #[cfg(debug_assertions)]
    if std::env::var_os("APP_NO_KEYBOARD").is_some() {
        return;
    }
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let labels: Vec<String> = handle
            .state::<Overlays>()
            .0
            .try_lock()
            .map(|open| {
                let player = open.player.iter().map(|at| label_for(&PLAYER, &at.id));
                player.chain(open.stage.iter().map(|at| label_for(&STAGE, &at.id))).collect()
            })
            .unwrap_or_default();
        for window in labels.iter().filter_map(|label| handle.get_webview_window(label)) {
            typing(&window, on);
        }
    });
}

/// Lets the lyrics window take the mouse and the keyboard and asks it to show
/// its parts for arranging (`on`), or makes it let every click through again.
/// Safe to call from any thread. Nothing happens without a lyrics window.
pub fn arrange_lyrics(app: &AppHandle, on: bool) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let labels: Vec<String> = handle
            .state::<Overlays>()
            .0
            .try_lock()
            .map(|open| open.lyrics.iter().map(|at| label_for(&LYRICS, &at.id)).collect())
            .unwrap_or_default();
        for window in labels.iter().filter_map(|label| handle.get_webview_window(label)) {
            if let Err(error) = window.set_ignore_cursor_events(!on) {
                eprintln!("could not arrange the lyrics: {error}");
                continue;
            }
            // A debug build can be told to leave the keyboard alone.
            #[cfg(debug_assertions)]
            let keyboard = std::env::var_os("APP_NO_KEYBOARD").is_none();
            #[cfg(not(debug_assertions))]
            let keyboard = true;
            if keyboard {
                typing(&window, on);
            }
            if on {
                let _ = window.emit(ARRANGE_EVENT, ());
            }
        }
    });
}

/// Asks the lyrics page to show its parts for arranging.
const ARRANGE_EVENT: &str = "lyrics:arrange";

/// Makes the player's window glass, or plain in calm, and tells the page which.
fn dress_player(app: &AppHandle, settings: &app_core::settings::Settings, open: &mut Open) {
    let Some(window) =
        open.player.first().and_then(|at| app.get_webview_window(&label_for(&PLAYER, &at.id)))
    else {
        // No window: the next one starts at rest and is dressed afresh.
        if open.player_glass.take().is_some() {
            player::rest(app);
        }
        return;
    };
    let wanted = player::wants_glass(app, settings);
    if open.player_glass != Some(wanted) {
        open.player_glass = Some(wanted);
        player::set_glass(app, glass(&window, wanted));
    }
}

/// Opens and closes the big screen's window. Where it is stays the user's: a
/// change to the display's free part leaves it where it is.
fn apply_stage_window(app: &AppHandle, left: Option<&WindowPlace>, actions: Vec<WindowAction>, open: &mut Vec<Display>) {
    for action in actions {
        match action {
            WindowAction::Open(free) => match open_stage_window(app, &free, left) {
                Ok(()) => open.push(free),
                Err(error) => eprintln!("could not open the {} on {}: {error}", STAGE_WINDOW.name, free.id),
            },
            WindowAction::Move(free) => {
                if let Some(current) = open.iter_mut().find(|d| d.id == free.id) {
                    *current = free;
                }
            }
            WindowAction::Close(id) => {
                if let Some(window) = app.get_webview_window(&label_for(&STAGE_WINDOW, &id)) {
                    let _ = window.destroy();
                }
                open.retain(|d| d.id != id);
            }
        }
    }
}

/// The big screen in a window of its own, where it was left (else in the
/// middle of `free`), shown without taking the keyboard from what the user
/// is doing. Its close button switches it off; where it is moved is kept.
fn open_stage_window(app: &AppHandle, free: &Display, left: Option<&WindowPlace>) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, label_for(&STAGE_WINDOW, &free.id), WebviewUrl::App(STAGE_WINDOW.page.into()))
        .title("iMusela")
        .min_inner_size(STAGE_WINDOW_SMALLEST.0, STAGE_WINDOW_SMALLEST.1)
        .focused(false)
        .visible(false)
        .additional_browser_args(crate::BROWSER_ARGS)
        .for_this_system()
        .build()?;
    let place = stage_window_place(free, left);
    // The place is the whole window, title bar and edges too; the size Tauri
    // sets is the part inside them.
    let (outer, inner) = (window.outer_size()?, window.inner_size()?);
    let edges = (outer.width.saturating_sub(inner.width), outer.height.saturating_sub(inner.height));
    let mut at = PhysicalPosition::new(place.x, place.y);
    let mut size = PhysicalSize::new(place.width.saturating_sub(edges.0), place.height.saturating_sub(edges.1));
    // For testing: off every monitor, at the size asked for (APP_STAGE_SIZE,
    // as 1366x768), so it never covers the user's screen.
    #[cfg(debug_assertions)]
    if std::env::var_os("APP_STAGE_OFFSCREEN").is_some() {
        at = PhysicalPosition::new(-12000, 0);
        if let Some((width, height)) = std::env::var("APP_STAGE_SIZE").ok().and_then(|asked| {
            let (width, height) = asked.split_once('x')?;
            Some((width.parse().ok()?, height.parse().ok()?))
        }) {
            size = PhysicalSize::new(width, height);
        }
    }
    window.set_position(at)?;
    window.set_size(size)?;
    let handle = app.clone();
    let moved = window.clone();
    window.on_window_event(move |event| match event {
        tauri::WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            let app = handle.clone();
            std::thread::spawn(move || crate::stage::stage_close(app));
        }
        tauri::WindowEvent::Moved(_) | tauri::WindowEvent::Resized(_) => {
            #[cfg(debug_assertions)]
            if std::env::var_os("APP_STAGE_OFFSCREEN").is_some() {
                return;
            }
            crate::stage::window_moved(&handle, &moved);
        }
        _ => {}
    });
    show_quietly(&window)
}

/// Brings the big screen's window up for the user, who asked for it:
/// restored if minimised, and in front. Safe to call from any thread; a
/// window still to open comes up by itself.
pub fn raise_stage_window(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let labels: Vec<String> = handle
            .state::<Overlays>()
            .0
            .try_lock()
            .map(|open| open.stage_window.iter().map(|at| label_for(&STAGE_WINDOW, &at.id)).collect())
            .unwrap_or_default();
        for window in labels.iter().filter_map(|label| handle.get_webview_window(label)) {
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
    });
}

/// Opens, moves and closes windows of one kind, and keeps `open` in step.
fn apply(app: &AppHandle, kind: &Kind, actions: Vec<WindowAction>, open: &mut Vec<Display>) {
    for action in actions {
        match action {
            WindowAction::Open(display) => match open_window(app, kind, &display) {
                Ok(()) => open.push(display),
                Err(error) => {
                    eprintln!("could not open the {} on {}: {error}", kind.name, display.id)
                }
            },
            WindowAction::Move(display) => {
                if let Some(window) = app.get_webview_window(&label_for(kind, &display.id)) {
                    let placed = if kind.behind_icons {
                        behind_icons(&window, &display)
                    } else {
                        place(&window, kind, &display)
                    };
                    if let Err(error) = placed {
                        eprintln!("could not move the {} on {}: {error}", kind.name, display.id);
                    }
                }
                if let Some(current) = open.iter_mut().find(|d| d.id == display.id) {
                    *current = display;
                }
            }
            WindowAction::Close(id) => {
                if let Some(window) = app.get_webview_window(&label_for(kind, &id)) {
                    let _ = window.destroy();
                }
                open.retain(|d| d.id != id);
            }
        }
    }
}

/// The part of `display` that the taskbar leaves free; the whole of it when
/// the system does not say.
fn free_part(app: &AppHandle, display: Display) -> Display {
    let monitors = app.available_monitors().unwrap_or_default();
    match monitors.iter().find(|monitor| monitor_id(monitor).as_ref() == Some(&display.id)) {
        Some(monitor) => {
            let free = monitor.work_area();
            Display {
                x: free.position.x,
                y: free.position.y,
                width: free.size.width,
                height: free.size.height,
                ..display
            }
        }
        None => display,
    }
}

/// Window labels allow few characters, so the display id is reduced to letters and digits.
fn label_for(kind: &Kind, display_id: &str) -> String {
    let safe: String = display_id.chars().filter(char::is_ascii_alphanumeric).collect();
    format!("{}{safe}", kind.label_prefix)
}

/// A see-through, click-through window over `area`: on top of everything, or
/// behind the desktop icons.
fn open_window(app: &AppHandle, kind: &Kind, area: &Display) -> tauri::Result<()> {
    let window =
        WebviewWindowBuilder::new(app, label_for(kind, &area.id), WebviewUrl::App(kind.page.into()))
            .transparent(!kind.full)
            .decorations(false)
            .always_on_top(!kind.behind_icons && !kind.full)
            .skip_taskbar(true)
            .shadow(false)
            .focused(false)
            .resizable(false)
            .visible(false)
            // Only a Mac asks: a click on a window in the background counts at once.
            .accept_first_mouse(true)
            .additional_browser_args(crate::BROWSER_ARGS)
            .for_this_system()
            .build()?;
    if kind.behind_icons {
        if let Err(error) = behind_icons(&window, area) {
            let _ = window.destroy();
            return Err(error);
        }
        return Ok(());
    }
    if kind.full && !keep_under(&window) {
        eprintln!("could not keep the {} under other windows", kind.name);
    }
    place(&window, kind, area)?;
    if kind.full {
        // For testing on a computer with one monitor: the big screen opens at
        // 1920 x 1080 off every monitor, so it never covers the user's screen.
        #[cfg(debug_assertions)]
        if std::env::var_os("APP_STAGE_OFFSCREEN").is_some() {
            window.set_position(PhysicalPosition::new(-12000, 0))?;
            window.set_size(PhysicalSize::new(1920, 1080))?;
            return show(&window, kind);
        }
        // Full screen over a whole monitor; over the part the taskbar leaves
        // free it is only placed there.
        // (On a Mac that would be a Space of its own, over the user's other apps.)
        if !cfg!(target_os = "macos") && whole_monitor(app, area) {
            window.set_fullscreen(true)?;
        }
    }
    if !kind.takes_clicks {
        window.set_ignore_cursor_events(true)?;
    }
    show(&window, kind)
}

/// Whether `area` is all of one of the connected monitors.
fn whole_monitor(app: &AppHandle, area: &Display) -> bool {
    let bounds = |d: &Display| (d.x, d.y, d.width, d.height);
    connected_displays(app).iter().any(|display| bounds(display) == bounds(area))
}

fn place(window: &WebviewWindow, kind: &Kind, area: &Display) -> tauri::Result<()> {
    let height = if kind.one_short { area.height.saturating_sub(1) } else { area.height };
    #[cfg(target_os = "macos")]
    return macos::put(window, area, height);
    #[cfg(not(target_os = "macos"))]
    {
        window.set_position(PhysicalPosition::new(area.x, area.y))?;
        window.set_size(PhysicalSize::new(area.width, height))
    }
}

/// Shows an app's window without taking the keyboard, keeping its place in
/// the taskbar and in Alt-Tab.
#[cfg(windows)]
fn show_quietly(window: &WebviewWindow) -> tauri::Result<()> {
    windows::show_quietly(window)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn show_quietly(window: &WebviewWindow) -> tauri::Result<()> {
    window.show()
}

#[cfg(target_os = "macos")]
fn show_quietly(window: &WebviewWindow) -> tauri::Result<()> {
    macos::show(window, app_core::mac::Place::Ordinary)
}

#[cfg(windows)]
fn show(window: &WebviewWindow, _kind: &Kind) -> tauri::Result<()> {
    windows::show_passive(window)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn show(window: &WebviewWindow, _kind: &Kind) -> tauri::Result<()> {
    window.show()
}

#[cfg(target_os = "macos")]
fn show(window: &WebviewWindow, kind: &Kind) -> tauri::Result<()> {
    use app_core::mac::Place;
    if kind.takes_clicks && !kind.full {
        macos::hover(window);
    }
    macos::show(window, if kind.full { Place::Under } else { Place::Over })
}

/// Puts the window behind the desktop icons, over `area`, and shows it.
#[cfg(windows)]
fn behind_icons(window: &WebviewWindow, area: &Display) -> tauri::Result<()> {
    windows::behind_icons(window, area)
}

#[cfg(target_os = "macos")]
fn behind_icons(window: &WebviewWindow, area: &Display) -> tauri::Result<()> {
    macos::put(window, area, area.height)?;
    macos::show(window, app_core::mac::Place::Desktop)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn behind_icons(_window: &WebviewWindow, _area: &Display) -> tauri::Result<()> {
    Err(tauri::Error::WindowNotFound)
}

/// Keeps the window under every other window. False when it could not.
#[cfg(windows)]
fn keep_under(window: &WebviewWindow) -> bool {
    windows::keep_under(window)
}

#[cfg(not(windows))]
fn keep_under(_window: &WebviewWindow) -> bool {
    true
}

/// Makes the window blur what is behind it, or stops it. True when it is glass now.
#[cfg(windows)]
fn glass(window: &WebviewWindow, on: bool) -> bool {
    windows::glass(window, on)
}

#[cfg(target_os = "macos")]
fn glass(window: &WebviewWindow, on: bool) -> bool {
    macos::glass(window, on)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn glass(_window: &WebviewWindow, _on: bool) -> bool {
    false
}

#[cfg(windows)]
fn typing(window: &WebviewWindow, on: bool) {
    windows::typing(window, on);
}

#[cfg(target_os = "macos")]
fn typing(window: &WebviewWindow, on: bool) {
    macos::typing(window, on);
}

#[cfg(not(any(windows, target_os = "macos")))]
fn typing(window: &WebviewWindow, on: bool) {
    if on {
        let _ = window.set_focus();
    }
}
