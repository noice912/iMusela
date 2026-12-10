//! Windows-only window styling for overlays.

use tauri::WebviewWindow;
use windows::core::{s, w};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetForegroundWindow, SetWindowLongPtrW, ShowWindow, GWL_EXSTYLE,
    SetWindowPos, HWND_BOTTOM, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SW_SHOWNOACTIVATE, WINDOWPOS, WM_WINDOWPOSCHANGING,
    WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

/// Shows the window without giving it keyboard focus and keeps it out of Alt-Tab.
/// Tauri's own `focused(false)`, `skip_taskbar(true)` and `show()` do neither
/// (measured in docs/measurements.md).
pub fn show_passive(window: &WebviewWindow) -> tauri::Result<()> {
    let hwnd = HWND(window.hwnd()?.0 as _);
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let style = (style | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize)
            & !(WS_EX_APPWINDOW.0 as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    Ok(())
}

/// Shows an ordinary app window without giving it keyboard focus: it keeps
/// its button in the taskbar and its place in Alt-Tab.
pub fn show_quietly(window: &WebviewWindow) -> tauri::Result<()> {
    let hwnd = HWND(window.hwnd()?.0 as _);
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    Ok(())
}

/// Keeps the window under every other window, just over the desktop, however
/// it is asked to come up: when it opens, when it is clicked or when it takes
/// the keyboard. Whatever the user has open stays over it. Must be called on
/// the thread that made the window; false when it could not be done.
pub fn keep_under(window: &WebviewWindow) -> bool {
    let Ok(hwnd) = window.hwnd() else {
        return false;
    };
    let hwnd = HWND(hwnd.0 as _);
    unsafe {
        if !SetWindowSubclass(hwnd, Some(stay_under), UNDER, 0).as_bool() {
            return false;
        }
        // A new window starts on top of the others; down it goes.
        SetWindowPos(hwnd, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)
            .is_ok()
    }
}

/// Which of the window's handlers `keep_under` adds.
const UNDER: usize = 0x756e_6472;

/// Every move of the window that would change its place among the others
/// puts it at the bottom instead (the desktop itself stays under it).
unsafe extern "system" fn stay_under(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    if message == WM_WINDOWPOSCHANGING {
        if let Some(position) = unsafe { (lparam.0 as *mut WINDOWPOS).as_mut() } {
            if !position.flags.contains(SWP_NOZORDER) {
                position.hwndInsertAfter = HWND_BOTTOM;
            }
        }
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

/// What `SetWindowCompositionAttribute` is handed to change how a window is
/// drawn over what is behind it.
#[repr(C)]
struct AccentPolicy {
    state: u32,
    flags: u32,
    /// Alpha, blue, green, red.
    colour: u32,
    animation: u32,
}

#[repr(C)]
struct CompositionData {
    attribute: u32,
    data: *mut core::ffi::c_void,
    size: usize,
}

type SetComposition = unsafe extern "system" fn(HWND, *mut CompositionData) -> i32;

const WCA_ACCENT_POLICY: u32 = 19;
const ACCENT_OFF: u32 = 0;
/// Blur with a tint, which Windows keeps up whether or not the window has focus.
const ACCENT_ACRYLIC_BLUR: u32 = 4;
/// A dark tint, mostly see-through.
const GLASS_TINT: u32 = 0x6016_1212;

/// Makes the window glass (a blur of what is behind it under a dark tint), or
/// takes that away again. Its corners are rounded either way, so the page's
/// own paint has the same outline. True when the window is glass now.
///
/// Windows' documented glass goes flat grey on a window without focus, and
/// this window never has focus, so the undocumented call that the system's own
/// surfaces use is asked for instead; when it is not there, the answer is
/// false and the page paints its own background (measured in docs/measurements.md).
pub fn glass(window: &WebviewWindow, on: bool) -> bool {
    let Ok(hwnd) = window.hwnd() else {
        return false;
    };
    let hwnd = HWND(hwnd.0 as _);
    unsafe {
        let corners = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corners as *const _ as _,
            std::mem::size_of_val(&corners) as u32,
        );
        let mut policy = AccentPolicy {
            state: if on { ACCENT_ACRYLIC_BLUR } else { ACCENT_OFF },
            flags: 2,
            colour: GLASS_TINT,
            animation: 0,
        };
        let mut data = CompositionData {
            attribute: WCA_ACCENT_POLICY,
            data: &mut policy as *mut _ as _,
            size: std::mem::size_of::<AccentPolicy>(),
        };
        // The function is not in the import library, so it is looked up by name.
        let Ok(user32) = GetModuleHandleW(w!("user32.dll")) else {
            return false;
        };
        let Some(found) = GetProcAddress(user32, s!("SetWindowCompositionAttribute")) else {
            return false;
        };
        let set: SetComposition = std::mem::transmute(found);
        set(hwnd, &mut data) != 0 && on
    }
}

/// Lets the window take the keyboard and gives it to it, or makes the window
/// refuse the keyboard again. A window that refuses it cannot be typed into,
/// so the player allows it only while its search field is open.
pub fn typing(window: &WebviewWindow, on: bool) {
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let hwnd = HWND(hwnd.0 as _);
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let style = if on {
            style & !(WS_EX_NOACTIVATE.0 as isize)
        } else {
            style | WS_EX_NOACTIVATE.0 as isize
        };
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
        if on {
            // Allowed because the user has just clicked this window.
            let _ = SetForegroundWindow(hwnd);
        }
    }
    if on {
        let _ = window.set_focus();
    }
}

/// Finds where windows behind the desktop icons go. On Windows 11 24H2 and
/// later the icons (`SHELLDLL_DefView`) and the wallpaper layer (`WorkerW`)
/// are both inside `Progman`; earlier, the wallpaper layer is a top-level
/// `WorkerW` behind the one holding the icons. Returns the parent and the
/// sibling to go behind (`None`: on top of the parent's children).
fn desktop_layer() -> Option<(HWND, Option<HWND>)> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, FindWindowW, SendMessageTimeoutW, SMTO_NORMAL,
    };
    unsafe {
        let progman = FindWindowW(w!("Progman"), None).ok()?;
        // Asks Explorer for the wallpaper layer; what it does itself when the
        // wallpaper slides from one picture to the next.
        let mut ignored = 0usize;
        SendMessageTimeoutW(progman, 0x052C, WPARAM(0xD), LPARAM(1), SMTO_NORMAL, 1000, Some(&mut ignored));
        let icons = FindWindowExW(Some(progman), None, w!("SHELLDLL_DefView"), None).ok();
        let worker = FindWindowExW(Some(progman), None, w!("WorkerW"), None).ok();
        if let Some(icons) = icons {
            let layer = if cfg!(debug_assertions) { std::env::var("APP_WALLPAPER_LAYER").ok() } else { None };
            let into_worker = layer.as_deref() == Some("worker");
            return match worker {
                Some(worker) if into_worker => Some((worker, None)),
                _ => Some((progman, Some(icons))),
            };
        }
        // Before 24H2: the top-level WorkerW that does not hold the icons.
        let mut after: Option<HWND> = None;
        loop {
            let next = FindWindowExW(None, after, w!("WorkerW"), None).ok()?;
            if FindWindowExW(Some(next), None, w!("SHELLDLL_DefView"), None).is_err() {
                return Some((next, None));
            }
            after = Some(next);
        }
    }
}

/// Puts the window behind the desktop icons, over `area` (screen pixels), and
/// shows it without taking the keyboard. Nothing on disk changes: closing the
/// window is all it takes to bring the user's own wallpaper back.
pub fn behind_icons(window: &WebviewWindow, area: &app_core::displays::Display) -> tauri::Result<()> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::ScreenToClient;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetParent, SetWindowPos, GWL_STYLE, HWND_TOP, SWP_FRAMECHANGED, SWP_NOACTIVATE,
        SWP_SHOWWINDOW, WS_CHILD, WS_POPUP,
    };
    let hwnd = HWND(window.hwnd()?.0 as _);
    let (parent, below) = desktop_layer().ok_or(tauri::Error::WindowNotFound)?;
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let style = (style | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize)
            & !(WS_EX_APPWINDOW.0 as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
        // A window with a parent must be a child window, not a pop-up: a
        // pop-up keeps behaving as a window of its own and is not drawn there.
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        SetWindowLongPtrW(hwnd, GWL_STYLE, (style | WS_CHILD.0 as isize) & !(WS_POPUP.0 as isize));
        SetParent(hwnd, Some(parent)).map_err(|_| tauri::Error::WindowNotFound)?;
        let mut corner = POINT { x: area.x, y: area.y };
        let _ = ScreenToClient(parent, &mut corner);
        let _ = SetWindowPos(
            hwnd,
            Some(below.unwrap_or(HWND_TOP)),
            corner.x,
            corner.y,
            area.width as i32,
            area.height as i32,
            SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
        );
    }
    Ok(())
}
