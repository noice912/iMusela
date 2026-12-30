//! What is playing on the computer: types, the rule for which session is followed,
//! and the operating-system source behind them.

use std::collections::HashMap;
use std::sync::mpsc::Sender;

#[cfg(windows)]
pub mod windows;
/// This system's source and buttons; a Mac build adds `macos.rs` with the same names.
#[cfg(windows)]
pub use windows::{WindowsMediaControl as SystemMediaControl, WindowsMediaSource as SystemMediaSource};
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "macos")]
pub use macos::{MacMediaControl as SystemMediaControl, MacMediaSource as SystemMediaSource};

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
    /// Where in the song the player last said it was.
    pub position_ms: u64,
    /// When the player said so, in milliseconds since 1970. `None` when the
    /// player gave no time. Players report the position only now and then, so
    /// "where is it now" is this report plus the time since.
    pub position_stamp_ms: Option<u64>,
}

/// How Apple Music for Windows joins the artist and the album.
const APPLE_MUSIC_JOIN: &str = " \u{2014} ";

/// The artist and album of what `app` plays, as the player gave them. Apple
/// Music for Windows gives no album and writes "artist — album" as the artist,
/// so that is split in two; anything else is left as it is.
pub fn artist_and_album(app: &SourceApp, artist: &str, album: &str) -> (String, String) {
    if *app == SourceApp::AppleMusic && album.trim().is_empty() {
        if let Some((name, album)) = artist.split_once(APPLE_MUSIC_JOIN) {
            if !name.trim().is_empty() && !album.trim().is_empty() {
                return (name.trim().to_string(), album.trim().to_string());
            }
        }
    }
    (artist.to_string(), album.to_string())
}

/// Names Spotify may give what plays while its DJ talks between songs, as
/// its title or its artist. Whole names only, so "DJ Khaled" is a song's artist.
const DJ_TITLES: [&str; 4] = ["dj", "dj x", "spotify dj", "ai dj"];
const DJ_ARTISTS: [&str; 4] = ["dj", "dj x", "spotify", "spotify dj"];

/// Whether what `app` plays, `track`, is Spotify's DJ talking rather than a
/// song: it has no lyrics, video or albums to look for.
pub fn is_dj_talking(app: &SourceApp, track: &Track) -> bool {
    let plain = |name: &str| name.trim().to_lowercase();
    *app == SourceApp::Spotify
        && (DJ_TITLES.contains(&plain(&track.title).as_str()) || DJ_ARTISTS.contains(&plain(&track.artist).as_str()))
}

impl Session {
    /// Whether the session's player is Spotify's DJ talking (see [`is_dj_talking`]).
    pub fn dj_talking(&self) -> bool {
        self.track.as_ref().is_some_and(|track| is_dj_talking(&self.app, track))
    }
}

/// A full snapshot of every session, sent whenever anything about any session changes.
#[derive(Clone, Debug, PartialEq)]
pub enum MediaEvent {
    Changed(Vec<Session>),
}

/// Something the user can ask of a player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Play,
    Pause,
    /// Play if paused, pause if playing.
    Toggle,
    Next,
    Previous,
    /// Jump to this many milliseconds from the start of the song.
    Seek(u64),
}

impl Command {
    /// The command with this name, as the player page sends it. `position_ms`
    /// is where to jump to, for "seek".
    pub fn named(name: &str, position_ms: Option<u64>) -> Option<Command> {
        match name {
            "play" => Some(Command::Play),
            "pause" => Some(Command::Pause),
            "toggle" => Some(Command::Toggle),
            "next" => Some(Command::Next),
            "previous" => Some(Command::Previous),
            "seek" => position_ms.map(Command::Seek),
            _ => None,
        }
    }
}

pub trait MediaControl {
    /// Asks the player behind the session with this id. An error says why it
    /// could not be asked. A player may also accept and then do nothing.
    /// Waits for the system's answer, so not for the main thread.
    fn send(&self, session_id: &str, command: Command) -> Result<(), String>;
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
    if lower.contains("applemusic") || lower == "com.apple.music" {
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

/// Remembers each source's cover, so it is not read from the system again on
/// every position update.
#[derive(Default)]
pub struct CoverCache {
    /// By source id: the track the cover belongs to, and the cover.
    by_source: HashMap<String, (String, Vec<u8>)>,
}

impl CoverCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// The remembered cover for this source and track, or else whatever `read`
    /// returns, remembered for next time. A failed read is not remembered.
    pub fn get_or_read(
        &mut self,
        source: &str,
        track: &str,
        read: impl FnOnce() -> Option<Vec<u8>>,
    ) -> Option<Vec<u8>> {
        if let Some((remembered, cover)) = self.by_source.get(source) {
            if remembered == track {
                return Some(cover.clone());
            }
        }
        let cover = read();
        match &cover {
            Some(bytes) => {
                self.by_source.insert(source.to_string(), (track.to_string(), bytes.clone()));
            }
            None => {
                self.by_source.remove(source);
            }
        }
        cover
    }

    /// The source said its song details changed. The cover may be new even
    /// when the title is not: players often send the title first.
    pub fn forget(&mut self, source: &str) {
        self.by_source.remove(source);
    }

    /// Drops the covers of sources that are no longer there.
    pub fn keep_only(&mut self, sources: &[String]) {
        self.by_source.retain(|source, _| sources.contains(source));
    }
}
