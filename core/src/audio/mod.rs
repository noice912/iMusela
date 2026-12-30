//! Hearing the music: the tap that captures what an app plays, and the beat
//! detector that reduces it to what the light needs.

use std::sync::mpsc::Sender;

use serde::Serialize;

use crate::media::{Session, SourceApp};

pub mod beat;
pub mod volume;
#[cfg(windows)]
pub mod windows;
/// This system's tap; a Mac build adds `macos.rs` with the same name.
#[cfg(windows)]
pub use windows::WindowsAudioTap as SystemAudioTap;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "macos")]
pub use macos::MacAudioTap as SystemAudioTap;

pub use beat::BeatDetector;

/// How many `BeatFrame`s describe one second of music.
pub const FRAMES_PER_SECOND: u32 = 60;

/// One sixtieth of a second of music.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct BeatFrame {
    /// Loudness against the recent loudest moment, 0.0 to 1.0.
    pub level: f32,
    /// True on the frame where a beat lands.
    pub onset: bool,
}

pub trait AudioTap {
    /// The process that plays this session's audio, when it can be found.
    fn process_for(&self, session: &Session) -> Option<u32>;
    /// Starts sending mono samples of what that process and its children play.
    /// Falls back to the whole system's output when no process is given or it
    /// cannot be captured alone. Returns the sample rate of what it sends.
    fn start(&self, process_id: Option<u32>, tx: Sender<Vec<f32>>) -> Result<u32, String>;
    fn stop(&self);
}

/// The executable that plays a source's audio, used to find its process.
pub fn exe_name_for(app: &SourceApp, id: &str) -> Option<String> {
    let exe = match app {
        SourceApp::Spotify => "Spotify.exe",
        SourceApp::AppleMusic => "AppleMusic.exe",
        SourceApp::Browser(name) => match name.as_str() {
            "Chrome" => "chrome.exe",
            "Edge" => "msedge.exe",
            "Firefox" => "firefox.exe",
            "Brave" => "brave.exe",
            "Opera" => "opera.exe",
            "Vivaldi" => "vivaldi.exe",
            "Arc" => "Arc.exe",
            _ => return None,
        },
        SourceApp::Other(_) => {
            // Classic desktop apps report their executable as the id.
            let file = id.rsplit(['\\', '/']).next().unwrap_or(id);
            return file.to_lowercase().ends_with(".exe").then(|| file.to_string());
        }
    };
    Some(exe.to_string())
}
