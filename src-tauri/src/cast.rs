//! Casting the big screen to a TV, like casting a video from a phone: the Cast
//! button opens Windows' own list of nearby TVs; once the one picked connects
//! (as a wireless display), it is made a screen of its own if it only copies
//! another, and the big screen moves onto it. When it disconnects, the big
//! screen goes back to where it was. Nothing is sent anywhere by the app: the
//! picture goes to the TV over Windows' own wireless display connection.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use app_core::cast::{cast_parent, find_tv, monitor_device_id, CastState, Output, Tv};
use tauri::{AppHandle, Emitter};

use crate::overlays;

const EVENT: &str = "stage:cast";
/// How long the app waits for a TV to be picked and connect.
const WAIT_FOR_TV: Duration = Duration::from_secs(150);
/// How often it looks while waiting, and while cast, for the TV going.
const LOOK_EVERY: Duration = Duration::from_millis(1200);
/// Windows' Cast list (the one Windows+K opens).
const CAST_LIST: &str = "ms-settings-connectabledevices:devicediscovery";

#[derive(Default)]
struct Cast {
    /// Waiting for a TV until then.
    looking_until: Option<Instant>,
    /// The TV the big screen is on: its display id and its name.
    tv: Option<(String, String)>,
    /// A copying TV was asked to become a screen of its own (asked once).
    extended: bool,
    /// The watch is running.
    watching: bool,
    /// Looks left in which the windows are brought in line again anyway: the
    /// app's own list of displays can catch up with Windows a little late.
    settle: u8,
}

/// About ten seconds of looks.
const SETTLE: u8 = 8;

static CAST: Mutex<Option<Cast>> = Mutex::new(None);

fn with<T>(change: impl FnOnce(&mut Cast) -> T) -> T {
    let mut held = CAST.lock().unwrap_or_else(|e| e.into_inner());
    change(held.get_or_insert_with(Cast::default))
}

/// The display the big screen is cast to, if it is.
pub fn tv_id() -> Option<String> {
    with(|cast| cast.tv.as_ref().map(|(id, _)| id.clone()))
}

fn state() -> CastState {
    with(|cast| match (&cast.tv, cast.looking_until) {
        (Some((_, name)), _) => CastState::On { tv: name.clone() },
        (None, Some(_)) => CastState::Looking,
        (None, None) => CastState::Off,
    })
}

fn tell(app: &AppHandle) {
    let _ = app.emit(EVENT, state());
}

/// The big screen's page asks how casting stands when it opens.
#[tauri::command]
pub fn stage_cast_state() -> CastState {
    state()
}

/// The Cast button (on the big screen or in the tray): opens Windows' list of
/// TVs. Already cast, the same list is where the TV is disconnected.
#[tauri::command(async)]
pub fn stage_cast(app: AppHandle) {
    start(&app);
}

pub fn start(app: &AppHandle) {
    open_cast_list();
    let begin = with(|cast| {
        if cast.tv.is_none() {
            cast.looking_until = Some(Instant::now() + WAIT_FOR_TV);
            cast.extended = false;
        }
        !std::mem::replace(&mut cast.watching, true)
    });
    tell(app);
    if begin {
        let app = app.clone();
        std::thread::spawn(move || watch(&app));
    }
}

/// The big screen was closed while cast: it leaves the TV (which stays
/// connected, showing the desktop, until disconnected in Windows).
pub fn stop(app: &AppHandle) {
    let was = with(|cast| {
        let was = cast.tv.is_some() || cast.looking_until.is_some();
        cast.tv = None;
        cast.looking_until = None;
        was
    });
    if was {
        tell(app);
        overlays::sync(app);
    }
}

/// Looks for the TV until it is there, then until it has gone.
fn watch(app: &AppHandle) {
    loop {
        std::thread::sleep(LOOK_EVERY);
        let found = find_tv(&outputs());
        let mut widen = false;
        let (changed, again, done) = with(|cast| {
            let looking = cast.looking_until.is_some_and(|until| Instant::now() < until);
            let mut changed = false;
            match &found {
                Tv::Own { id, name } if cast.tv.is_some() || looking => {
                    if cast.tv.as_ref().map(|(known, _)| known) != Some(id) {
                        cast.tv = Some((id.clone(), name.clone()));
                        cast.looking_until = None;
                        changed = true;
                    }
                }
                Tv::Copying { .. } if looking && !cast.extended => {
                    cast.extended = true;
                    widen = true;
                }
                Tv::None if cast.tv.is_some() => {
                    cast.tv = None;
                    changed = true;
                }
                _ => {}
            }
            if cast.looking_until.is_some() && !looking {
                cast.looking_until = None;
                changed = true;
            }
            if changed {
                cast.settle = SETTLE;
            }
            let again = !changed && cast.settle > 0;
            cast.settle = cast.settle.saturating_sub(1);
            let done = cast.tv.is_none() && cast.looking_until.is_none();
            if done {
                cast.watching = false;
            }
            (changed, again, done)
        });
        // Outside the lock: Windows tells every window about the change, and
        // the app's own answer to that asks which display is the TV.
        if widen {
            extend();
        }
        if changed {
            tell(app);
        }
        if changed || again {
            overlays::sync(app);
        }
        if done {
            return;
        }
    }
}

#[cfg(windows)]
fn open_cast_list() {
    // Explorer opens a link of this kind as clicking it would.
    if let Err(error) = std::process::Command::new("explorer.exe").arg(CAST_LIST).spawn() {
        eprintln!("could not open the Cast list: {error}");
    }
}

/// What Windows is showing a picture on right now.
#[cfg(windows)]
fn outputs() -> Vec<Output> {
    use windows::Win32::Devices::Display::{
        DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QueryDisplayConfig,
        DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
        DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_MIRACAST,
        DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_SOURCE_DEVICE_NAME, DISPLAYCONFIG_TARGET_DEVICE_NAME,
        QDC_ONLY_ACTIVE_PATHS,
    };
    use windows::Win32::Foundation::ERROR_SUCCESS;

    let text = |wide: &[u16]| String::from_utf16_lossy(&wide[..wide.iter().position(|&c| c == 0).unwrap_or(wide.len())]);
    unsafe {
        let (mut paths, mut modes) = (0u32, 0u32);
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut paths, &mut modes) != ERROR_SUCCESS {
            return Vec::new();
        }
        let mut path_list = vec![DISPLAYCONFIG_PATH_INFO::default(); paths as usize];
        let mut mode_list = vec![DISPLAYCONFIG_MODE_INFO::default(); modes as usize];
        if QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut paths,
            path_list.as_mut_ptr(),
            &mut modes,
            mode_list.as_mut_ptr(),
            None,
        ) != ERROR_SUCCESS
        {
            return Vec::new();
        }
        path_list.truncate(paths as usize);
        path_list
            .iter()
            .map(|path| {
                let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
                    header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                        r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                        size: std::mem::size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
                        adapterId: path.sourceInfo.adapterId,
                        id: path.sourceInfo.id,
                    },
                    ..Default::default()
                };
                let source_name = if DisplayConfigGetDeviceInfo(&mut source.header) == 0 {
                    text(&source.viewGdiDeviceName)
                } else {
                    String::new()
                };
                let mut target = DISPLAYCONFIG_TARGET_DEVICE_NAME {
                    header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                        r#type: DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
                        size: std::mem::size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32,
                        adapterId: path.targetInfo.adapterId,
                        id: path.targetInfo.id,
                    },
                    ..Default::default()
                };
                let (name, device) = if DisplayConfigGetDeviceInfo(&mut target.header) == 0 {
                    (text(&target.monitorFriendlyDeviceName), text(&target.monitorDevicePath))
                } else {
                    (String::new(), String::new())
                };
                // Windows' own Miracast says so; some graphics drivers call a TV
                // cast to HDMI, and only what it hangs off tells.
                let wireless = path.targetInfo.outputTechnology == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_MIRACAST
                    || monitor_device_id(&device).and_then(|id| parent_of(&id)).is_some_and(|parent| cast_parent(&parent));
                Output { source: source_name, wireless, name }
            })
            .collect()
    }
}

/// The id of the device a device hangs off, such as the Wi-Fi Direct
/// connection a TV cast to hangs off.
#[cfg(windows)]
fn parent_of(device: &str) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::Devices::DeviceAndDriverInstallation::{
        CM_Get_Device_IDW, CM_Get_Parent, CM_Locate_DevNodeW, CM_LOCATE_DEVNODE_NORMAL, CR_SUCCESS,
    };
    let wide: Vec<u16> = device.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let mut node = 0u32;
        if CM_Locate_DevNodeW(&mut node, PCWSTR(wide.as_ptr()), CM_LOCATE_DEVNODE_NORMAL) != CR_SUCCESS {
            return None;
        }
        let mut parent = 0u32;
        if CM_Get_Parent(&mut parent, node, 0) != CR_SUCCESS {
            return None;
        }
        let mut id = [0u16; 512];
        if CM_Get_Device_IDW(parent, &mut id, 0) != CR_SUCCESS {
            return None;
        }
        let end = id.iter().position(|&c| c == 0).unwrap_or(id.len());
        Some(String::from_utf16_lossy(&id[..end]))
    }
}

/// Makes every screen one of its own (as Windows+P's "Extend" does), so a TV
/// that only copies the main screen becomes one the big screen can fill.
#[cfg(windows)]
fn extend() {
    use windows::Win32::Devices::Display::{SetDisplayConfig, SDC_APPLY, SDC_TOPOLOGY_EXTEND};
    let answer = unsafe { SetDisplayConfig(None, None, SDC_APPLY | SDC_TOPOLOGY_EXTEND) };
    if answer != 0 {
        eprintln!("could not give the TV a screen of its own: {answer}");
    }
}

/// The displays that were there before the TV was asked for.
#[cfg(target_os = "macos")]
static BEFORE: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// A Mac lets no app open its list of TVs; the Displays page of System
/// Settings has it (AirPlay), and is where the TV is disconnected.
#[cfg(target_os = "macos")]
fn open_cast_list() {
    if tv_id().is_none() {
        let there = app_core::mac::screens().into_iter().map(|screen| screen.id).collect();
        *BEFORE.lock().unwrap_or_else(|e| e.into_inner()) = there;
    }
    // On a thread of its own: System Settings can take a moment to come up.
    std::thread::spawn(|| {
        if let Err(error) = app_core::open::show_displays() {
            eprintln!("could not open the Displays settings: {error}");
        }
    });
}

/// A display that came after the TV was asked for is the TV.
#[cfg(target_os = "macos")]
fn outputs() -> Vec<Output> {
    let before = BEFORE.lock().unwrap_or_else(|e| e.into_inner());
    app_core::mac::screens()
        .into_iter()
        .map(|screen| Output { wireless: !before.contains(&screen.id), source: screen.id, name: String::new() })
        .collect()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn open_cast_list() {}
#[cfg(not(any(windows, target_os = "macos")))]
fn outputs() -> Vec<Output> {
    Vec::new()
}
#[cfg(not(windows))]
fn extend() {}

#[cfg(all(test, windows))]
mod tests {
    /// Reads what this computer shows a picture on, changing nothing: each
    /// output is named by the display it shows, as the app's displays are.
    #[test]
    fn outputs_are_named_by_their_display() {
        let outputs = super::outputs();
        println!("{outputs:#?}");
        for output in &outputs {
            assert!(output.source.starts_with(r"\\.\DISPLAY"), "{output:?}");
        }
    }
}
