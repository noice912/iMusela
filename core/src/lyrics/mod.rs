//! Lyrics in time with the song: where the song is now (`clock`), reading
//! time-stamped lyrics (`lrc`), and choosing the right ones for a song.

pub mod clock;
pub mod lrc;
pub mod lrclib;
pub mod shelf;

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
    pub fn from_track(track: &Track) -> Option<Song> {
        let duration_ms = track.duration_ms.filter(|ms| *ms > 0)?;
        if track.title.trim().is_empty() {
            return None;
        }
        Some(Song {
            title: track.title.clone(),
            artist: track.artist.clone(),
            album: track.album.clone(),
            duration_ms,
        })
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
pub fn choose<'a>(song: &Song, candidates: &'a [Candidate]) -> Option<&'a Candidate> {
    let title = plain_title(&song.title);
    let album = letters_and_digits(&song.album.to_lowercase());
    let apart = |candidate: &Candidate| candidate.duration_ms.abs_diff(song.duration_ms);
    candidates
        .iter()
        .filter(|c| c.synced.as_deref().is_some_and(|words| !words.trim().is_empty()))
        .filter(|c| apart(c) <= LENGTH_TOLERANCE_MS)
        .filter(|c| plain_title(&c.title) == title)
        .filter(|c| share_an_artist(&song.artist, &c.artist))
        // The same album is the same recording; after that, the closest length.
        .min_by_key(|c| (letters_and_digits(&c.album.to_lowercase()) != album, apart(c)))
}

/// A title as it is compared: small letters and digits only, without what is
/// often added after the name ("(Live)", "- Remastered 2011", "feat. X").
fn plain_title(title: &str) -> String {
    let lower = title.to_lowercase();
    let mut cut = without_brackets(&lower);
    for marker in [" - ", " feat. ", " feat ", " ft. ", " featuring "] {
        if let Some(at) = cut.find(marker) {
            cut.truncate(at);
        }
    }
    let plain = letters_and_digits(&cut);
    // A title that is nothing but extras is compared whole.
    if plain.is_empty() {
        letters_and_digits(&lower)
    } else {
        plain
    }
}

/// The text with everything in round or square brackets taken out.
fn without_brackets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

fn letters_and_digits(text: &str) -> String {
    // Apostrophes vanish rather than split a word: "don't" is "dont".
    let joined = text
        .chars()
        .filter(|c| !matches!(c, '\'' | '\u{2019}' | '\u{2018}'))
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>();
    joined.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether two artist credits name at least one artist in common. Credits
/// list several artists in many ways ("A, B", "A & B", "A feat. B").
fn share_an_artist(ours: &str, theirs: &str) -> bool {
    let ours = artists(ours);
    let theirs = artists(theirs);
    ours.iter().any(|name| theirs.contains(name))
}

fn artists(credit: &str) -> Vec<String> {
    let mut credit = credit.to_lowercase();
    for marker in [" feat. ", " feat ", " ft. ", " featuring ", " & ", " x ", ";", "/"] {
        credit = credit.replace(marker, ",");
    }
    credit.split(',').map(letters_and_digits).filter(|name| !name.is_empty()).collect()
}
