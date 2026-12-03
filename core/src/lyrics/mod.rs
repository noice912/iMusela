//! Lyrics in time with the song: where the song is now (`clock`), reading
//! time-stamped lyrics (`lrc`), and choosing the right ones for a song.

pub mod clock;
pub mod lrc;

use serde::Serialize;

use crate::media::Track;

/// A match is only trusted when its length is this close to the song's.
pub const LENGTH_TOLERANCE_MS: u64 = 2_000;

/// One line of lyrics and when it is sung, in milliseconds from the start.
/// An empty line is a pause in the singing.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Line {
    pub at_ms: u64,
    pub text: String,
}

/// What is needed to look a song's lyrics up and to check the answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: u64,
}

impl Song {
    /// `None` for something with no title or no known length (a podcast, a
    /// video, a player that says little): its lyrics could not be checked.
    pub fn from_track(_track: &Track) -> Option<Song> {
        None
    }
}

/// One set of lyrics somebody offers for a song.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: u64,
    /// Time-stamped lyrics, when there are any.
    pub synced: Option<String>,
}

/// Somewhere lyrics come from.
pub trait LyricsSource {
    /// The lines for this song, or an empty list when there are none.
    fn find(&self, song: &Song) -> Result<Vec<Line>, String>;
}

/// The candidate that is this song, if any is: same title, same artist, length
/// within two seconds, and time-stamped. The wrong song's words are worse than
/// none, so anything doubtful is turned down.
pub fn choose<'a>(_song: &Song, _candidates: &'a [Candidate]) -> Option<&'a Candidate> {
    None
}
