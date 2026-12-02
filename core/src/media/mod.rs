//! What is playing on the computer: types, the rule for which session is followed,
//! and the operating-system source behind them.

use std::sync::mpsc::Sender;

#[cfg(windows)]
pub mod windows;

#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: Option<u64>,
    pub artwork: Option<Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SourceApp {
    AppleMusic,
    Spotify,
    Browser(String),
    Other(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    /// The system's source app id; stable for the life of the app and used as the choice key.
    pub id: String,
    pub app: SourceApp,
    pub track: Option<Track>,
    pub playing: bool,
    pub position_ms: u64,
}

/// A full snapshot of every session, sent whenever anything about any session changes.
#[derive(Clone, Debug, PartialEq)]
pub enum MediaEvent {
    Changed(Vec<Session>),
}

pub trait MediaSource {
    fn sessions(&self) -> Vec<Session>;
    /// Sends one snapshot immediately, then another on every change. No polling.
    fn subscribe(&self, tx: Sender<MediaEvent>);
}

const BROWSERS: [(&str, &str); 6] = [
    ("chrome", "Chrome"),
    ("msedge", "Edge"),
    ("firefox", "Firefox"),
    ("brave", "Brave"),
    ("opera", "Opera"),
    ("vivaldi", "Vivaldi"),
];

/// Decides the kind of app from the system's source app id, ignoring case.
pub fn source_app_from_id(id: &str) -> SourceApp {
    let lower = id.to_lowercase();
    if lower.contains("spotify") {
        return SourceApp::Spotify;
    }
    if lower.contains("applemusic") {
        return SourceApp::AppleMusic;
    }
    for (needle, name) in BROWSERS {
        if lower.contains(needle) {
            return SourceApp::Browser(name.to_string());
        }
    }
    // "arc" is too short to match inside words (search, archive), so it must be a whole token.
    if lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|token| token == "arc")
    {
        return SourceApp::Browser("Arc".to_string());
    }
    SourceApp::Other(id.to_string())
}

fn rank(app: &SourceApp) -> u8 {
    match app {
        SourceApp::AppleMusic => 0,
        SourceApp::Spotify => 1,
        SourceApp::Browser(_) => 2,
        SourceApp::Other(_) => 3,
    }
}

/// Which session to follow, as its id. In order: the user's choice if it exists;
/// the session followed last time if it is still playing; the only playing session;
/// the first playing session ranked Apple Music, Spotify, browser, other.
pub fn pick_followed(
    sessions: &[Session],
    user_choice: Option<&str>,
    last: Option<&str>,
) -> Option<String> {
    if let Some(choice) = user_choice {
        if sessions.iter().any(|s| s.id == choice) {
            return Some(choice.to_string());
        }
    }
    if let Some(last) = last {
        if sessions.iter().any(|s| s.id == last && s.playing) {
            return Some(last.to_string());
        }
    }
    // The first minimum keeps the system's order among equal ranks, and also covers
    // the single-playing-session case.
    sessions
        .iter()
        .filter(|s| s.playing)
        .min_by_key(|s| rank(&s.app))
        .map(|s| s.id.clone())
}
