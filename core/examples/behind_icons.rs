//! Proof for phase 7: can a window sit behind the desktop icons on this build?
//!
//!   cargo run -p app-core --example behind_icons
//!
//! Prints how the desktop is layered, puts a small window of one odd colour
//! behind the icons for a few seconds, asks Windows to draw the desktop (the
//! desktop alone, without the windows in front of it) and counts the pixels of
//! that colour. Nothing is saved: the desktop's picture is never looked at,
//! only counted. The window is gone when the program ends.

#[cfg(windows)]
fn main() {
    proof::run();
}

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
mod proof {
    use windows::core::{w, BOOL, PCWSTR};
    use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleBitmap, CreateCompatibleDC, CreateSolidBrush, DeleteDC, DeleteObject, GetDC,
        GetDIBits, GetPixel, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::*;

    /// An odd colour nothing on a desktop is likely to be: (250, 0, 250).
    const TEST: u32 = 0x00FA00FA;

    fn class(window: HWND) -> String {
        let mut name = [0u16; 128];
        let length = unsafe { GetClassNameW(window, &mut name) };
        String::from_utf16_lossy(&name[..length as usize])
    }

    fn rect(window: HWND) -> RECT {
        let mut area = RECT::default();
        unsafe {
            let _ = GetWindowRect(window, &mut area);
        }
        area
    }

    fn children(parent: HWND) -> Vec<HWND> {
        let mut found = Vec::new();
        let mut child = unsafe { GetWindow(parent, GW_CHILD) }.unwrap_or_default();
        while !child.is_invalid() {
            found.push(child);
            child = unsafe { GetWindow(child, GW_HWNDNEXT) }.unwrap_or_default();
        }
        found
    }

    unsafe extern "system" fn each_top(window: HWND, list: LPARAM) -> BOOL {
        let list = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
        list.push(window);
        true.into()
    }

    fn describe(label: &str, window: HWND) {
        let area = rect(window);
        let visible = unsafe { IsWindowVisible(window) }.as_bool();
        println!(
            "{label}{} visible {visible} at ({}, {}) {}x{}",
            class(window),
            area.left,
            area.top,
            area.right - area.left,
            area.bottom - area.top
        );
    }

    unsafe extern "system" fn paint(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        unsafe { DefWindowProcW(window, message, w, l) }
    }

    /// How many pixels of the desktop's own picture are the test colour.
    fn count(progman: HWND) -> (usize, usize) {
        let area = rect(progman);
        let (width, height) = (area.right - area.left, area.bottom - area.top);
        unsafe {
            let screen = GetDC(None);
            let memory = CreateCompatibleDC(Some(screen));
            let bitmap = CreateCompatibleBitmap(screen, width, height);
            let old = SelectObject(memory, bitmap.into());
            // 2 = PW_RENDERFULLCONTENT: what DWM would show, children included.
            let _ = PrintWindow(progman, memory, PRINT_WINDOW_FLAGS(2));
            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    biHeight: -height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut pixels = vec![0u32; (width * height) as usize];
            GetDIBits(memory, bitmap, 0, height as u32, Some(pixels.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS);
            SelectObject(memory, old);
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(memory);
            ReleaseDC(None, screen);
            // GetDIBits gives 0x00RRGGBB; the test colour is the same either way round.
            let hits = pixels.iter().filter(|&&p| p & 0x00FF_FFFF == TEST).count();
            (hits, pixels.len())
        }
    }

    /// A point where nothing stands in front of the desktop, if there is one.
    fn bare_spot(progman: HWND) -> Option<POINT> {
        let area = rect(progman);
        let desktop = |window: HWND| {
            let mut at = window;
            loop {
                if at.is_invalid() {
                    return false;
                }
                if at == progman {
                    return true;
                }
                // The parent proper; GetParent gives a pop-up's owner instead.
                at = unsafe { GetAncestor(at, GA_PARENT) };
            }
        };
        // From the bottom right: icons usually sit at the top left.
        for y in (area.top + 400..area.bottom - 400).rev().step_by(40) {
            for x in (area.left + 600..area.right - 300).rev().step_by(40) {
                let point = POINT { x, y };
                if desktop(unsafe { WindowFromPoint(point) }) {
                    return Some(point);
                }
            }
        }
        None
    }

    /// The colour of one screen pixel, as 0x00BBGGRR.
    fn pixel(point: POINT) -> u32 {
        unsafe {
            let screen = GetDC(None);
            let colour = GetPixel(screen, point.x, point.y);
            ReleaseDC(None, screen);
            colour.0
        }
    }

    pub fn run() {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let progman = FindWindowW(w!("Progman"), PCWSTR::null()).unwrap_or_default();
            if progman.is_invalid() {
                println!("no Progman: the desktop is not Explorer's");
                return;
            }
            // Only look: is the test colour on screen where the desktop shows?
            if std::env::var_os("PROBE").is_some() {
                let layer = |parent: HWND| -> String {
                    children(parent)
                        .into_iter()
                        .map(|c| {
                            let mut process = 0u32;
                            GetWindowThreadProcessId(c, Some(&mut process));
                            let area = rect(c);
                            format!("{}[pid {process}, {}x{} at {},{}, visible {}]", class(c), area.right - area.left, area.bottom - area.top, area.left, area.top, IsWindowVisible(c).as_bool())
                        })
                        .collect::<Vec<_>>()
                        .join(" > ")
                };
                println!("probe: Progman holds {}", layer(progman));
                if let Some(worker) = children(progman).into_iter().find(|&c| class(c) == "WorkerW") {
                    println!("probe: WorkerW holds {}", layer(worker));
                }
                match bare_spot(progman) {
                    Some(point) => println!(
                        "probe: where the desktop shows, the screen is {}",
                        if pixel(point) == TEST { "THE TEST COLOUR" } else { "not the test colour" }
                    ),
                    None => println!("probe: windows cover the whole desktop"),
                }
                return;
            }
            // Asks Explorer to make the layer wallpaper programs draw on. It
            // is what Explorer itself does when the wallpaper slides; harmless.
            let mut ignored = 0usize;
            SendMessageTimeoutW(progman, 0x052C, WPARAM(0xD), LPARAM(0x1), SMTO_NORMAL, 1000, Some(&mut ignored));

            println!("-- the desktop, top to bottom");
            describe("Progman: ", progman);
            for child in children(progman) {
                describe("  child: ", child);
                for grandchild in children(child) {
                    describe("    child: ", grandchild);
                }
            }
            let mut tops: Vec<HWND> = Vec::new();
            let _ = EnumWindows(Some(each_top), LPARAM(&mut tops as *mut _ as isize));
            for top in tops.iter().filter(|&&t| class(t) == "WorkerW") {
                let holds_icons = children(*top).iter().any(|&c| class(c) == "SHELLDLL_DefView");
                describe(if holds_icons { "top WorkerW with the icons: " } else { "top WorkerW: " }, *top);
            }

            let icons_in_progman = children(progman).into_iter().find(|&c| class(c) == "SHELLDLL_DefView");
            let worker_in_progman = children(progman).into_iter().find(|&c| class(c) == "WorkerW");
            let (parent, below) = match (icons_in_progman, worker_in_progman) {
                // Windows 11 24H2 and later: the icons and the wallpaper layer
                // are both inside Progman; ours goes between them.
                (Some(icons), worker) => match (std::env::var("INTO").as_deref(), worker) {
                    // Into the wallpaper layer, on top of whatever draws there.
                    (Ok("worker"), Some(worker)) => (worker, Some(HWND_TOP)),
                    (Ok("top"), _) => (progman, Some(HWND_TOP)),
                    _ => (progman, Some(icons)),
                },
                // Earlier: a top-level WorkerW behind the one with the icons.
                _ => {
                    let behind = tops.iter().copied().find(|&t| {
                        class(t) == "WorkerW" && !children(t).iter().any(|&c| class(c) == "SHELLDLL_DefView")
                    });
                    (behind.unwrap_or(progman), None)
                }
            };
            println!("-- the test window goes into {} {}", class(parent), if below.is_some() { "(under the icons)" } else { "" });

            let instance = GetModuleHandleW(None).unwrap_or_default();
            let brush = CreateSolidBrush(COLORREF(TEST));
            let kind = WNDCLASSW {
                lpfnWndProc: Some(paint),
                hInstance: instance.into(),
                lpszClassName: w!("BehindIconsProof"),
                hbrBackground: brush,
                ..Default::default()
            };
            RegisterClassW(&kind);
            let window = CreateWindowExW(
                WS_EX_NOACTIVATE,
                w!("BehindIconsProof"),
                w!(""),
                WS_POPUP,
                0,
                0,
                400,
                300,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .expect("window");
            let before = count(progman);
            let spot = bare_spot(progman);
            match spot {
                Some(point) => println!("-- the desktop shows at one point; its pixel there is {}", if pixel(point) == TEST { "the test colour already" } else { "not the test colour" }),
                None => println!("-- windows cover the whole desktop: no point to check"),
            }
            let place = spot.map_or(POINT { x: 40, y: 40 }, |p| POINT { x: p.x - 200, y: p.y - 150 });
            // Control: the same window as an ordinary one at the bottom of the
            // pile, just above the desktop. If the screen does not show it
            // there, the point is covered and the check below means nothing.
            let _ = SetWindowPos(window, Some(HWND_BOTTOM), place.x, place.y, 400, 300, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            let until = std::time::Instant::now() + std::time::Duration::from_millis(800);
            let mut message = MSG::default();
            while std::time::Instant::now() < until {
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&message);
                }
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
            if let Some(point) = spot {
                println!("-- control, an ordinary window at the bottom: the screen shows {}", if pixel(point) == TEST { "the test colour (the check works)" } else { "something else (the point is covered; the check means nothing)" });
            }
            let _ = ShowWindow(window, SW_HIDE);
            let style = GetWindowLongPtrW(window, GWL_STYLE);
            SetWindowLongPtrW(window, GWL_STYLE, (style | WS_CHILD.0 as isize) & !(WS_POPUP.0 as isize));
            SetParent(window, Some(parent)).expect("parent");
            if std::env::var_os("LAYERED").is_some() {
                // A layered child is composed by DWM on its own, not drawn
                // into its parent's surface.
                let style = GetWindowLongPtrW(window, GWL_EXSTYLE);
                SetWindowLongPtrW(window, GWL_EXSTYLE, style | WS_EX_LAYERED.0 as isize);
                let _ = SetLayeredWindowAttributes(window, COLORREF(0), 255, LWA_ALPHA);
            }
            let mut inside = place;
            let _ = windows::Win32::Graphics::Gdi::ScreenToClient(parent, &mut inside);
            let _ = SetWindowPos(window, below, inside.x, inside.y, 400, 300, SWP_NOACTIVATE);
            let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
            let mut message = MSG::default();
            let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
            while std::time::Instant::now() < until {
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&message);
                }
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
            let order: Vec<String> = children(parent).into_iter().map(|c| if c == window { "OURS".into() } else { class(c) }).collect();
            println!("-- {}'s children, top to bottom: {}", class(parent), order.join(" > "));
            if let Some(point) = spot {
                println!(
                    "-- with the test window under that point, the screen shows {}",
                    if pixel(point) == TEST { "THE TEST COLOUR: it is visible behind the icons" } else { "something else: not visible there" }
                );
            }
            let after = count(progman);
            println!(
                "-- test colour in the desktop's own picture: {} pixels before, {} with the window (of {})",
                before.0, after.0, after.1
            );
            let _ = DestroyWindow(window);
            let gone = count(progman);
            println!("-- after it closed: {} pixels", gone.0);
            let _ = DeleteObject(brush.into());
        }
    }
}
