//! Playing a song inside iMusela itself: a window of the app's own, never
//! shown, plays the song's video from YouTube with its sound. What it plays
//! is one more session, beside the ones Windows and the browser report.

use serde::Deserialize;

use crate::media::{Session, SourceApp, Track};

/// The session id of what plays in iMusela; no system session has it.
pub const ENGINE_ID: &str = "imusela";
/// The name it goes by, as the app it plays in.
pub const NAME: &str = "iMusela";

/// What the in-app player last said about its song.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InAppReport {
    pub title: String,
    pub artist: String,
    #[serde(default)]
    pub album: String,
    #[serde(default)]
    pub duration_ms: Option<u64>,
    #[serde(default)]
    pub position_ms: u64,
    pub playing: bool,
    /// The song has played to its end.
    #[serde(default)]
    pub ended: bool,
    /// When it was said, in milliseconds since 1970; set by the app.
    #[serde(default)]
    pub stamp_ms: u64,
}

/// Whether the session with this id is the in-app player.
pub fn is_engine(id: &str) -> bool {
    id == ENGINE_ID
}

/// The app Windows names for a window of iMusela's own when it plays with
/// sound: the in-app player, seen a second time, as a browser.
const OWN_WINDOW: &str = "msedgewebview2.exe";

/// The sessions, with what plays in iMusela (if anything) after them. While
/// something does, the system's session for the player's window goes: it is
/// the same song, and followed in its place, its buttons would reach a page
/// that cannot go to the next song.
pub fn fold(mut sessions: Vec<Session>, report: Option<&InAppReport>) -> Vec<Session> {
    if let Some(report) = report {
        sessions.retain(|session| !session.id.eq_ignore_ascii_case(OWN_WINDOW));
        sessions.push(Session {
            id: ENGINE_ID.to_string(),
            app: SourceApp::Other(NAME.to_string()),
            track: Some(Track {
                title: report.title.clone(),
                artist: report.artist.clone(),
                album: report.album.clone(),
                duration_ms: report.duration_ms,
                artwork: None,
            }),
            playing: report.playing,
            position_ms: report.position_ms,
            position_stamp_ms: Some(report.stamp_ms),
        });
    }
    sessions
}

/// A song waiting its turn in the in-app player, as a list (a playlist, an
/// album) gave it.
#[derive(Clone, Debug, PartialEq)]
pub struct QueuedSong {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// Its id in Spotify, which the pool finds its video by.
    pub spotify_id: Option<String>,
    pub duration_ms: Option<u64>,
}

/// What previous does.
#[derive(Clone, Debug, PartialEq)]
pub enum Back {
    /// The song playing starts again.
    Restart,
    /// The song before it plays.
    Song(QueuedSong),
}

/// How far into a song previous starts it again rather than going back.
const RESTART_AFTER_MS: u64 = 3_000;

/// The songs the in-app player plays one after another, and which one it is on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Queue {
    songs: Vec<QueuedSong>,
    at: usize,
}

impl Queue {
    /// The songs, starting at `at` (the last one when past the end).
    pub fn new(songs: Vec<QueuedSong>, at: usize) -> Queue {
        let at = at.min(songs.len().saturating_sub(1));
        Queue { songs, at }
    }

    pub fn current(&self) -> Option<&QueuedSong> {
        self.songs.get(self.at)
    }

    /// The next song, now the current one; `None` at the end.
    pub fn advance(&mut self) -> Option<QueuedSong> {
        let next = self.songs.get(self.at + 1)?.clone();
        self.at += 1;
        Some(next)
    }

    /// Previous, `position_ms` into the song playing.
    pub fn back(&mut self, position_ms: u64) -> Back {
        if position_ms > RESTART_AFTER_MS || self.at == 0 || self.songs.is_empty() {
            return Back::Restart;
        }
        self.at -= 1;
        Back::Song(self.songs[self.at].clone())
    }
}
