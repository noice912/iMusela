//! Windows: the power facts, and being told when they change.
//!
//! One thread owns a window that is never shown. Windows tells that window when
//! the power source, battery saver or Energy Saver changes, and the shell tells
//! it when a full-screen window opens or closes. Nothing is polled; while
//! nothing changes the thread sleeps in its message loop.

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::sync::mpsc::Sender;
use std::thread;

use windows::core::{w, GUID};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITORINFOEXW, MONITOR_DEFAULTTONULL,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{
    GetSystemPowerStatus, RegisterPowerSettingNotification, POWERBROADCAST_SETTING,
    SYSTEM_POWER_STATUS,
};
use windows::Win32::System::SystemServices::{GUID_ACDC_POWER_SOURCE, GUID_POWER_SAVING_STATUS};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Shell::{SHAppBarMessage, ABM_NEW, ABN_FULLSCREENAPP, APPBARDATA};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClassNameW, GetForegroundWindow,
    GetMessageW, GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindow,
    IsWindowVisible, IsZoomed, PostQuitMessage, RegisterClassW, RegisterWindowMessageW,
    DEVICE_NOTIFY_WINDOW_HANDLE, GWL_STYLE, MSG, PBT_POWERSETTINGCHANGE, WM_APP,
    WM_POWERBROADCAST, WNDCLASSW, WS_CAPTION, WS_EX_TOOLWINDOW, WS_POPUP,
};

use super::fullscreen::{Front, Tracker};
use super::{PowerFacts, PowerSource};

/// Energy Saver (Windows 11 24H2 and later): 0 off, 1 on, 2 on with high
/// savings. Newer than the bindings, so it is spelled out here.
const GUID_ENERGY_SAVER_STATUS: GUID = GUID::from_u128(0x550e8400_e29b_41d4_a716_446655440000);

/// The message the shell uses to tell this window about full-screen windows.
const FULLSCREEN_NOTICE: u32 = WM_APP + 1;

/// Windows that fill a display without being "something full screen".
const NOT_FULL_SCREEN: [&str; 4] = ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"];

pub struct WindowsPowerSource;

impl WindowsPowerSource {
    pub fn new() -> Self {
        Self
    }
}

impl Default for WindowsPowerSource {
    fn default() -> Self {
        Self::new()
    }
}

impl PowerSource for WindowsPowerSource {
    fn facts(&self) -> PowerFacts {
        let (on_battery, battery_saver) = read_power();
        let mut tracker = Tracker::new();
        let fullscreen = tracker.notice(true, front().as_ref(), still_covers);
        PowerFacts { on_battery, energy_saver: battery_saver, fullscreen }
    }

    fn subscribe(&self, tx: Sender<PowerFacts>) {
        thread::spawn(move || watch(tx));
    }
}

/// What the watching thread knows. It lives on that thread only.
struct Watch {
    tx: Sender<PowerFacts>,
    on_battery: bool,
    battery_saver: bool,
    energy_saver: bool,
    tracker: Tracker,
    sent: Option<PowerFacts>,
}

impl Watch {
    fn facts(&self) -> PowerFacts {
        PowerFacts {
            on_battery: self.on_battery,
            energy_saver: self.battery_saver || self.energy_saver,
            fullscreen: self.tracker.displays(),
        }
    }

    /// Sends the facts if they differ from the last ones sent. Returns whether
    /// anyone is still listening.
    fn tell(&mut self) -> bool {
        let facts = self.facts();
        if self.sent.as_ref() == Some(&facts) {
            return true;
        }
        self.sent = Some(facts.clone());
        self.tx.send(facts).is_ok()
    }

    fn power_setting(&mut self, setting: GUID, value: u32) {
        if setting == GUID_ACDC_POWER_SOURCE {
            // 0 is mains; 1 is the battery and 2 a short-term supply.
            self.on_battery = value != 0;
        } else if setting == GUID_POWER_SAVING_STATUS {
            self.battery_saver = value != 0;
        } else if setting == GUID_ENERGY_SAVER_STATUS {
            self.energy_saver = value != 0;
        }
    }

    fn fullscreen(&mut self, opened: bool) {
        self.tracker.notice(opened, front().as_ref(), still_covers);
    }
}

thread_local! {
    static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) };
    /// The message the shell broadcasts when the taskbar is made again.
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

/// Lets the watch take in one change, then passes the facts on if they differ.
/// Stops the thread once nobody listens any more.
fn changed(change: impl FnOnce(&mut Watch)) {
    let listening = WATCH.with(|watch| match watch.try_borrow_mut() {
        Ok(mut watch) => match watch.as_mut() {
            Some(watch) => {
                change(watch);
                watch.tell()
            }
            None => true,
        },
        // Windows called back while another change was being taken in.
        Err(_) => true,
    });
    if !listening {
        unsafe { PostQuitMessage(0) };
    }
}

fn watch(tx: Sender<PowerFacts>) {
    let (on_battery, battery_saver) = read_power();
    let mut tracker = Tracker::new();
    tracker.notice(true, front().as_ref(), still_covers);
    WATCH.with(|watch| {
        *watch.borrow_mut() =
            Some(Watch { tx, on_battery, battery_saver, energy_saver: false, tracker, sent: None });
    });
    changed(|_| {});

    unsafe {
        let instance = match GetModuleHandleW(None) {
            Ok(instance) => instance,
            Err(err) => return eprintln!("could not watch power and full screen: {err}"),
        };
        let class = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: instance.into(),
            lpszClassName: w!("app-power-watch"),
            ..Default::default()
        };
        // Fails harmlessly when the class is already there.
        RegisterClassW(&class);
        // Never shown.
        let hwnd = match CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("app-power-watch"),
            w!(""),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        ) {
            Ok(hwnd) => hwnd,
            Err(err) => return eprintln!("could not watch power and full screen: {err}"),
        };

        // Windows answers each of these straight away with the value as it is now.
        for (setting, name) in [
            (GUID_ACDC_POWER_SOURCE, "the power source"),
            (GUID_POWER_SAVING_STATUS, "battery saver"),
            (GUID_ENERGY_SAVER_STATUS, "Energy Saver"),
        ] {
            if let Err(err) =
                RegisterPowerSettingNotification(HANDLE(hwnd.0), &setting, DEVICE_NOTIFY_WINDOW_HANDLE)
            {
                eprintln!("could not watch {name}: {err}");
            }
        }

        TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        watch_fullscreen(hwnd);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            DispatchMessageW(&msg);
        }
    }
}

/// Asks the shell to tell this window when a full-screen window opens or closes.
fn watch_fullscreen(hwnd: HWND) {
    let mut bar = APPBARDATA {
        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
        hWnd: hwnd,
        uCallbackMessage: FULLSCREEN_NOTICE,
        ..Default::default()
    };
    if unsafe { SHAppBarMessage(ABM_NEW, &mut bar) } == 0 {
        eprintln!("could not watch for full-screen windows");
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_POWERBROADCAST && wparam.0 as u32 == PBT_POWERSETTINGCHANGE && lparam.0 != 0 {
        let setting = lparam.0 as *const POWERBROADCAST_SETTING;
        if (*setting).DataLength as usize >= std::mem::size_of::<u32>() {
            let id = (*setting).PowerSetting;
            let value = (std::ptr::addr_of!((*setting).Data) as *const u32).read_unaligned();
            changed(|watch| watch.power_setting(id, value));
        }
        return LRESULT(1);
    }
    if msg == FULLSCREEN_NOTICE {
        if wparam.0 as u32 == ABN_FULLSCREENAPP {
            let opened = lparam.0 != 0;
            changed(|watch| watch.fullscreen(opened));
        }
        return LRESULT(0);
    }
    if msg != 0 && msg == TASKBAR_CREATED.get() {
        // The shell started again and forgot this window.
        watch_fullscreen(hwnd);
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

/// (on battery, battery saver on), read once. A machine that cannot say counts
/// as plugged in.
fn read_power() -> (bool, bool) {
    let mut status = SYSTEM_POWER_STATUS::default();
    match unsafe { GetSystemPowerStatus(&mut status) } {
        Ok(()) => (status.ACLineStatus == 0, status.SystemStatusFlag == 1),
        Err(_) => (false, false),
    }
}

/// The window in front, unless it is the desktop, the taskbar or one of this
/// app's own windows.
fn front() -> Option<Front> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut process = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut process));
        if process == GetCurrentProcessId() {
            return None;
        }
        let mut name = [0u16; 64];
        let len = GetClassNameW(hwnd, &mut name).max(0) as usize;
        let class = String::from_utf16_lossy(&name[..len]);
        if NOT_FULL_SCREEN.contains(&class.as_str()) {
            return None;
        }
        let (display, area) = display_of(hwnd)?;
        Some(Front { display, window: hwnd.0 as isize, covers: fills(hwnd, &area) })
    }
}

/// Whether a window noted earlier is still there and still fills that display.
fn still_covers(display: &str, window: isize) -> bool {
    let hwnd = HWND(window as *mut c_void);
    if !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
        return false;
    }
    match display_of(hwnd) {
        Some((name, area)) => name == display && fills(hwnd, &area),
        None => false,
    }
}

/// The name of the display a window is on (for example `\\.\DISPLAY1`) and
/// that display's whole area.
fn display_of(hwnd: HWND) -> Option<(String, RECT)> {
    unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL);
        if monitor.is_invalid() {
            return None;
        }
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if !GetMonitorInfoW(monitor, &mut info as *mut MONITORINFOEXW as *mut MONITORINFO).as_bool() {
            return None;
        }
        let len = info.szDevice.iter().position(|&c| c == 0).unwrap_or(info.szDevice.len());
        Some((String::from_utf16_lossy(&info.szDevice[..len]), info.monitorInfo.rcMonitor))
    }
}

/// Whether a window fills a display the way a game or a video does.
fn fills(hwnd: HWND, display: &RECT) -> bool {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return false;
        }
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return false;
        }
        let covers = rect.left <= display.left
            && rect.top <= display.top
            && rect.right >= display.right
            && rect.bottom >= display.bottom;
        // A maximised window with a title bar fills the display only when the
        // taskbar hides itself. That is ordinary work, not full screen.
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let titled = style & WS_CAPTION.0 == WS_CAPTION.0;
        covers && !(IsZoomed(hwnd).as_bool() && titled)
    }
}
