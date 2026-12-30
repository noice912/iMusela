//! Hearing the music on a Mac: a Core Audio "process tap", which copies what
//! an app plays without changing it. macOS asks the user once whether iMusela
//! may record the system's sound; until then, or after a no, it hears silence
//! and the light rests.

use std::ffi::{c_int, c_void};
use std::sync::mpsc::Sender;
use std::sync::Mutex;

use super::AudioTap;
use crate::mac;
use crate::media::{Session, SourceApp};

struct Running {
    tap: *mut c_void,
    /// Where the samples go; freed once the tap has stopped.
    tx: *mut Sender<Vec<f32>>,
}

// Only ever used behind the lock below.
unsafe impl Send for Running {}

#[derive(Default)]
pub struct MacAudioTap {
    running: Mutex<Option<Running>>,
}

impl MacAudioTap {
    pub fn new() -> Self {
        Self::default()
    }
}

/// The bundle id of the app a session plays in; `None` when that is not known
/// (a music site in some browser, or iMusela itself, whose sound comes from
/// the system's web view): then the whole Mac is listened to.
pub fn bundle_for(app: &SourceApp, id: &str) -> Option<String> {
    let bundle = match app {
        SourceApp::Spotify => mac::SPOTIFY,
        SourceApp::AppleMusic => mac::MUSIC,
        SourceApp::Browser(name) => match name.as_str() {
            "Chrome" => "com.google.Chrome",
            "Edge" => "com.microsoft.edgemac",
            "Firefox" => "org.mozilla.firefox",
            "Brave" => "com.brave.Browser",
            "Opera" => "com.operasoftware.Opera",
            "Vivaldi" => "com.vivaldi.Vivaldi",
            "Arc" => "company.thebrowser.Browser",
            _ => return None,
        },
        SourceApp::Other(_) => return id.starts_with("com.").then(|| id.to_string()),
    };
    Some(bundle.to_string())
}

/// Called by the system about a hundred times a second.
extern "C" fn hear(context: *mut c_void, samples: *const f32, count: c_int) {
    if count <= 0 {
        return;
    }
    let tx = unsafe { &*(context as *const Sender<Vec<f32>>) };
    let samples = unsafe { std::slice::from_raw_parts(samples, count as usize) };
    // Nobody listening any more is fine: the tap is about to be stopped.
    let _ = tx.send(samples.to_vec());
}

impl AudioTap for MacAudioTap {
    fn process_for(&self, session: &Session) -> Option<u32> {
        mac::pid(&bundle_for(&session.app, &session.id)?)
    }

    fn start(&self, process_id: Option<u32>, tx: Sender<Vec<f32>>) -> Result<u32, String> {
        self.stop();
        let tx = Box::into_raw(Box::new(tx));
        let (mut rate, mut error) = (0f64, 0);
        let tap = unsafe { mac::im_tap_start(process_id.unwrap_or(0) as c_int, hear, tx.cast(), &mut rate, &mut error) };
        if tap.is_null() {
            drop(unsafe { Box::from_raw(tx) });
            return Err(format!("the system's sound could not be listened to ({error})"));
        }
        *self.running.lock().unwrap_or_else(|e| e.into_inner()) = Some(Running { tap, tx });
        Ok(rate.round() as u32)
    }

    fn stop(&self) {
        if let Some(running) = self.running.lock().unwrap_or_else(|e| e.into_inner()).take() {
            unsafe {
                // Returns only once nothing is handed over any more.
                mac::im_tap_stop(running.tap);
                drop(Box::from_raw(running.tx));
            }
        }
    }
}

impl Drop for MacAudioTap {
    fn drop(&mut self) {
        self.stop();
    }
}
