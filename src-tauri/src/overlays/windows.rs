//! Windows-only window styling for overlays.

use tauri::WebviewWindow;
use windows::core::{s, w};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetForegroundWindow, SetWindowLongPtrW, ShowWindow, GWL_EXSTYLE,
    SW_SHOWNOACTIVATE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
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
