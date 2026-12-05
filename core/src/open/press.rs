//! Presses one named button in another program's window, the way a screen
//! reader does: through Windows' accessibility interface (UI Automation).
//! Nothing is clicked or typed, the mouse does not move, and the window is not
//! brought to the front.
//!
//! Used to start a song in Spotify: opening a song's link there only selects
//! it, but each song's row has a play button named "Play <song> by <artists>".
//! Opening the link also brings Spotify's window up, so how its windows were
//! shown is noted first and put back after.

use std::path::Path;
use std::time::{Duration, Instant};

use std::mem::ManuallyDrop;

use windows::core::{BOOL, BSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationInvokePattern, TreeScope_Children, TreeScope_Descendants,
    UIA_ButtonControlTypeId, UIA_ListItemControlTypeId, UIA_CONTROLTYPE_ID, UIA_ControlTypePropertyId, UIA_InvokePatternId, UIA_NamePropertyId,
};
use windows::Win32::System::Variant::{VariantClear, VARENUM, VARIANT, VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_BSTR, VT_I4};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic, IsWindow,
    IsWindowVisible, LockSetForegroundWindow, SetForegroundWindow, ShowWindow, LSFW_LOCK, LSFW_UNLOCK, SW_HIDE,
    SW_MINIMIZE, SW_RESTORE,
};

use super::{focus_back, put_back, FocusBack, Shown};
use windows::core::PWSTR;

/// How often the windows are looked at again while the button is not there
/// yet (a page that was just opened is still drawing its rows).
const LOOK_EVERY: Duration = Duration::from_millis(250);
/// The longest button name looked for.
const MOST_NAME_CHARS: usize = 600;

/// Presses the button called exactly `name` in a visible window of the program
/// whose file is `program` (such as "Spotify.exe"), looking again until it is
/// there or `within` has passed. `Ok(true)` once pressed, `Ok(false)` when no
/// such button showed up in time.
pub fn press_button(program: &str, name: &str, within: Duration) -> Result<bool, String> {
    if name.is_empty() || name.chars().count() > MOST_NAME_CHARS {
        return Ok(false);
    }
    on_own_thread(program, Wanted::Named(name.to_string()), within)
}

/// Presses the first button whose name `matches` in a visible window of the
/// program whose file is `program`, as [`press_button`] does.
pub fn press_button_where(program: &str, matches: fn(&str) -> bool, within: Duration) -> Result<bool, String> {
    on_own_thread(program, Wanted::Matching(Box::new(matches), UIA_ButtonControlTypeId), within)
}

/// Presses the first row of a list (such as a song's row on an album's page)
/// whose name `matches`, in a visible window of the program whose file is
/// `program`, as [`press_button`] does.
pub fn press_row_where(
    program: &str,
    matches: impl Fn(&str) -> bool + Send + 'static,
    within: Duration,
) -> Result<bool, String> {
    on_own_thread(program, Wanted::Matching(Box::new(matches), UIA_ListItemControlTypeId), within)
}

/// Whether Spotify's DJ button (see [`super::dj_button_at`]) is in a visible
/// window of the program whose file is `program`, and with `press`, presses
/// it. Looks once: `Ok(false)` when it is not there.
pub fn dj_button(program: &str, press: bool) -> Result<bool, String> {
    let program = program.to_string();
    std::thread::spawn(move || unsafe {
        let started = CoInitializeEx(None, COINIT_MULTITHREADED);
        let found = find_dj_button(&program, press);
        if started.is_ok() {
            CoUninitialize();
        }
        found
    })
    .join()
    .map_err(|_| "the DJ's button could not be looked for".to_string())?
}

unsafe fn find_dj_button(program: &str, press: bool) -> Result<bool, String> {
    let automation: IUIAutomation =
        CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).map_err(|error| error.to_string())?;
    let mut text = value(VT_BSTR, VARIANT_0_0_0 { bstrVal: ManuallyDrop::new(BSTR::from(super::DJ_BUTTON_AREA)) });
    let is_area = automation.CreatePropertyCondition(UIA_NamePropertyId, &text);
    let _ = VariantClear(&mut text);
    let is_area = is_area.map_err(|error| error.to_string())?;
    let anything = automation.CreateTrueCondition().map_err(|error| error.to_string())?;
    for window in windows_of(program, true) {
        let Ok(root) = automation.ElementFromHandle(window) else { continue };
        let Ok(area) = root.FindFirst(TreeScope_Descendants, &is_area) else { continue };
        let Ok(parts) = area.FindAll(TreeScope_Children, &anything) else { continue };
        let parts: Vec<_> = (0..parts.Length().unwrap_or(0)).filter_map(|at| parts.GetElement(at).ok()).collect();
        let named: Vec<(bool, String)> = parts
            .iter()
            .map(|part| {
                let button = part.CurrentControlType().is_ok_and(|kind| kind == UIA_ButtonControlTypeId);
                let name = part.CurrentName().map(|name| name.to_string()).unwrap_or_default();
                (button, name)
            })
            .collect();
        let Some(at) = super::dj_button_at(&named) else { continue };
        if !press {
            return Ok(true);
        }
        let invoke = parts[at]
            .GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
            .map_err(|error| error.to_string())?;
        return invoke.Invoke().map(|()| true).map_err(|error| error.to_string());
    }
    Ok(false)
}

/// The button looked for.
enum Wanted {
    /// The button called exactly this.
    Named(String),
    /// The first part of this kind whose name matches.
    Matching(Box<dyn Fn(&str) -> bool + Send>, UIA_CONTROLTYPE_ID),
}

fn on_own_thread(program: &str, wanted: Wanted, within: Duration) -> Result<bool, String> {
    let program = program.to_string();
    // A thread of its own, so the accessibility interface is set up the same
    // way whatever thread asks.
    std::thread::spawn(move || {
        unsafe {
            let started = CoInitializeEx(None, COINIT_MULTITHREADED);
            let pressed = press(&program, &wanted, within);
            if started.is_ok() {
                CoUninitialize();
            }
            pressed
        }
    })
    .join()
    .map_err(|_| "the button could not be looked for".to_string())?
}

unsafe fn press(program: &str, wanted: &Wanted, within: Duration) -> Result<bool, String> {
    let automation: IUIAutomation =
        CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).map_err(|error| error.to_string())?;
    let kind = match wanted {
        Wanted::Named(_) => UIA_ButtonControlTypeId,
        Wanted::Matching(_, kind) => *kind,
    };
    let is_button = automation
        .CreatePropertyCondition(UIA_ControlTypePropertyId, &value(VT_I4, VARIANT_0_0_0 { lVal: kind.0 }))
        .map_err(|error| error.to_string())?;
    let condition = match wanted {
        Wanted::Named(name) => {
            let mut text = value(VT_BSTR, VARIANT_0_0_0 { bstrVal: ManuallyDrop::new(BSTR::from(name.as_str())) });
            let is_named = automation.CreatePropertyCondition(UIA_NamePropertyId, &text);
            // The condition keeps its own copy of the name.
            let _ = VariantClear(&mut text);
            let is_named = is_named.map_err(|error| error.to_string())?;
            automation.CreateAndCondition(&is_button, &is_named).map_err(|error| error.to_string())?
        }
        Wanted::Matching(..) => is_button,
    };
    let until = Instant::now() + within;
    loop {
        for window in windows_of(program, true) {
            let Ok(root) = automation.ElementFromHandle(window) else { continue };
            let button = match wanted {
                Wanted::Named(_) => root.FindFirst(TreeScope_Descendants, &condition).ok(),
                Wanted::Matching(matches, _) => root.FindAll(TreeScope_Descendants, &condition).ok().and_then(|buttons| {
                    let count = buttons.Length().unwrap_or(0);
                    (0..count).filter_map(|at| buttons.GetElement(at).ok()).find(|button| {
                        button.CurrentName().is_ok_and(|name| {
                            let name = name.to_string();
                            name.chars().count() <= MOST_NAME_CHARS && matches(&name)
                        })
                    })
                }),
            };
            let Some(button) = button else { continue };
            let Ok(invoke) = button.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId) else {
                continue;
            };
            return invoke.Invoke().map(|()| true).map_err(|error| error.to_string());
        }
        if Instant::now() >= until {
            return Ok(false);
        }
        std::thread::sleep(LOOK_EVERY);
    }
}

/// A value of kind `kind` for the accessibility interface.
fn value(kind: VARENUM, held: VARIANT_0_0_0) -> VARIANT {
    VARIANT {
        Anonymous: VARIANT_0 {
            Anonymous: ManuallyDrop::new(VARIANT_0_0 {
                vt: kind,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: held,
            }),
        },
    }
}

/// How a program's top-level windows were shown, noted before its window is
/// brought up, to put them back after (see [`put_windows_back`]).
#[derive(Debug, Default)]
pub struct NotedWindows(Vec<(isize, Shown)>);

/// Notes how each titled top-level window of the program whose file is
/// `program` is shown right now.
pub fn note_windows(program: &str) -> NotedWindows {
    NotedWindows(
        windows_of(program, false)
            .into_iter()
            .filter(|window| unsafe { GetWindowTextLengthW(*window) } > 0)
            .map(|window| (window.0 as isize, shown(window)))
            .collect(),
    )
}

/// Minimises or hides again each noted window that was minimised or hidden and
/// has since come up. Nothing else is touched.
pub fn put_windows_back(noted: &NotedWindows) {
    for (handle, was) in &noted.0 {
        let window = HWND(*handle as *mut _);
        if !unsafe { IsWindow(Some(window)) }.as_bool() {
            continue;
        }
        let how = match put_back(*was, shown(window)) {
            Some(Shown::Minimised) => SW_MINIMIZE,
            Some(Shown::Hidden) => SW_HIDE,
            _ => continue,
        };
        unsafe {
            let _ = ShowWindow(window, how);
        }
    }
}

/// The window that had the focus (the keyboard and mouse) before a link was
/// opened in another program, to give it back after: see [`give_focus_back`].
#[derive(Debug)]
pub struct NotedFocus {
    window: isize,
    minimised: bool,
}

/// Notes the window that has the focus right now; `None` when none has.
pub fn note_focus() -> Option<NotedFocus> {
    let window = unsafe { GetForegroundWindow() };
    if window.is_invalid() {
        return None;
    }
    Some(NotedFocus { window: window.0 as isize, minimised: unsafe { IsIconic(window) }.as_bool() })
}

/// While `on`, other programs may not take the focus (Windows allows this to
/// the program in front, which the app is when its player was just used).
/// Windows ends it by itself too, when the user presses Alt or clicks
/// elsewhere.
pub fn hold_focus(on: bool) {
    unsafe {
        let _ = LockSetForegroundWindow(if on { LSFW_LOCK } else { LSFW_UNLOCK });
    }
}

/// Gives the focus back to the noted window if the program whose file is
/// `program` took it, restoring the window first if it was minimised when the
/// focus went (a full-screen game is). If the user has moved on to anything
/// else, nothing is done.
pub fn give_focus_back(noted: &NotedFocus, program: &str) {
    let window = HWND(noted.window as *mut _);
    unsafe {
        if !IsWindow(Some(window)).as_bool() {
            return;
        }
        let front = GetForegroundWindow();
        if front == window {
            return;
        }
        let taken = !front.is_invalid() && is_of(front, program);
        match focus_back(noted.minimised, IsIconic(window).as_bool(), taken) {
            FocusBack::Leave => {}
            FocusBack::Focus => {
                let _ = SetForegroundWindow(window);
            }
            FocusBack::RestoreAndFocus => {
                let _ = ShowWindow(window, SW_RESTORE);
                let _ = SetForegroundWindow(window);
            }
        }
    }
}

/// How `window` is shown.
fn shown(window: HWND) -> Shown {
    unsafe {
        if !IsWindowVisible(window).as_bool() {
            Shown::Hidden
        } else if IsIconic(window).as_bool() {
            Shown::Minimised
        } else {
            Shown::Open
        }
    }
}

/// The top-level windows of the program whose file is `program`; only the
/// visible ones when `visible_only`.
fn windows_of(program: &str, visible_only: bool) -> Vec<HWND> {
    struct Search<'a> {
        program: &'a str,
        visible_only: bool,
        found: Vec<HWND>,
    }
    unsafe extern "system" fn each(window: HWND, search: LPARAM) -> BOOL {
        let search = unsafe { &mut *(search.0 as *mut Search) };
        let shows = !search.visible_only || unsafe { IsWindowVisible(window) }.as_bool();
        if shows && is_of(window, search.program) {
            search.found.push(window);
        }
        BOOL(1)
    }
    let mut search = Search { program, visible_only, found: Vec::new() };
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut search as *mut Search as isize));
    }
    search.found
}

/// Whether `window` belongs to the program whose file is `program`.
fn is_of(window: HWND, program: &str) -> bool {
    unsafe {
        let mut id = 0u32;
        GetWindowThreadProcessId(window, Some(&mut id));
        if id == 0 {
            return false;
        }
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) else { return false };
        let mut path = [0u16; 1024];
        let mut length = path.len() as u32;
        let read = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut length);
        let _ = CloseHandle(process);
        if read.is_err() {
            return false;
        }
        let path = String::from_utf16_lossy(&path[..length as usize]);
        Path::new(&path)
            .file_name()
            .is_some_and(|file| file.to_string_lossy().eq_ignore_ascii_case(program))
    }
}
