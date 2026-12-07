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
    /// When it was said, in milliseconds since 1970; set by the app.
    #[serde(default)]
    pub stamp_ms: u64,
}

/// Whether the session with this id is the in-app player.
pub fn is_engine(id: &str) -> bool {
    id == ENGINE_ID
}

/// The sessions, with what plays in iMusela (if anything) after them.
pub fn fold(mut sessions: Vec<Session>, report: Option<&InAppReport>) -> Vec<Session> {
    if let Some(report) = report {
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
