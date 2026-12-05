//! Lyrics in time with the song: where the song is now (`clock`), reading
//! time-stamped lyrics (`lrc`), and choosing the right ones for a song.

pub mod clock;
pub mod lrc;
pub mod lrclib;
pub mod shelf;

use serde::{Deserialize, Serialize};

use crate::media::Track;
use crate::words::{letters_and_digits, without_brackets};

/// A match is only trusted when its length is this close to the song's.
pub const LENGTH_TOLERANCE_MS: u64 = 2_000;
/// The deeper search allows a little more: a video's version of a song often
/// runs a few seconds longer or shorter.
pub const LOOSE_TOLERANCE_MS: u64 = 8_000;

/// One line of lyrics and when it is sung, in milliseconds from the start.
/// An empty line is a pause in the singing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
    /// The words without times, when there are any.
    pub plain: Option<String>,
}

/// Somewhere lyrics come from.
pub trait LyricsSource {
    /// The lines for this song, or an empty list when there are none. A
    /// `deeper` search asks more ways and settles for plain lyrics.
    fn find(&self, song: &Song, deeper: bool) -> Result<Vec<Line>, String>;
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
        // A record of a line or two is usually a placeholder; then the same
        // album is the same recording; after that, the closest length.
        .min_by_key(|c| (sketchy(c), letters_and_digits(&c.album.to_lowercase()) != album, apart(c)))
}

/// Like `choose`, for the deeper search: the length may be up to eight seconds
/// out, and plain lyrics will do when no time-stamped ones match. Time-stamped
/// ones still come first; the title and an artist must still be the same.
pub fn choose_loosely<'a>(song: &Song, candidates: &'a [Candidate]) -> Option<&'a Candidate> {
    let title = plain_title(&song.title);
    let has = |words: &Option<String>| words.as_deref().is_some_and(|words| !words.trim().is_empty());
    let apart = |candidate: &Candidate| candidate.duration_ms.abs_diff(song.duration_ms);
    candidates
        .iter()
        .filter(|c| has(&c.synced) || has(&c.plain))
        .filter(|c| apart(c) <= LOOSE_TOLERANCE_MS)
        .filter(|c| plain_title(&c.title) == title)
        .filter(|c| share_an_artist(&song.artist, &c.artist))
        .min_by_key(|c| (!has(&c.synced), sketchy(c), apart(c)))
}

/// Fewer than four lines of words: most likely a placeholder, not the song.
fn sketchy(candidate: &Candidate) -> bool {
    let lines = |words: &Option<String>| {
        words.as_deref().map_or(0, |words| words.lines().filter(|line| !line.trim().is_empty()).count())
    };
    lines(&candidate.synced).max(lines(&candidate.plain)) < 4
}

/// The song as the deeper search asks about it. YouTube's channels name the
/// artist "Name - Topic" or "NameVEVO", and its videos are often titled
/// "Artist - Song (Official Video)".
pub fn cleaned(song: &Song) -> Song {
    let mut artist = song.artist.trim();
    for tail in [" - Topic", "VEVO", "Vevo"] {
        if let Some(cut) = artist.strip_suffix(tail) {
            artist = cut.trim();
        }
    }
    let mut clean = Song { artist: artist.to_string(), ..song.clone() };
    if let Some((before, after)) = song.title.split_once(" - ") {
        // Without spaces too: channels run the name together ("RickAstley").
        let squeezed = |text: &str| letters_and_digits(&text.to_lowercase()).replace(' ', "");
        let (named, ours) = (squeezed(before), squeezed(artist));
        if !after.trim().is_empty() && (ours.is_empty() || named == ours) {
            clean.title = after.trim().to_string();
            clean.artist = before.trim().to_string();
        }
    }
    clean
}

/// The lines to show from what was chosen: its time-stamped lyrics, or else
/// its plain ones spread over the song.
pub fn lines_of(candidate: &Candidate, duration_ms: u64) -> Vec<Line> {
    let stamped = candidate.synced.as_deref().map(lrc::parse).unwrap_or_default();
    if !stamped.is_empty() {
        return stamped;
    }
    candidate.plain.as_deref().map(|plain| spread(plain, duration_ms)).unwrap_or_default()
}

/// Plain lyrics given rough times: spread from a little after the start to a
/// little before the end, a longer line taking a little longer.
pub fn spread(plain: &str, duration_ms: u64) -> Vec<Line> {
    let lines: Vec<&str> = plain.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    if lines.is_empty() {
        return Vec::new();
    }
    let start = duration_ms * 6 / 100;
    let span = duration_ms * 86 / 100;
    let weight = |line: &str| line.chars().count() as u64 + 12;
    let total: u64 = lines.iter().map(|line| weight(line)).sum();
    let mut before = 0u64;
    lines
        .iter()
        .map(|text| {
            let at_ms = start + span * before / total;
            before += weight(text);
            Line { at_ms, text: (*text).to_string() }
        })
        .collect()
}

/// The most lyrics can be nudged either way, in milliseconds.
pub const MAX_NUDGE_MS: i64 = 10_000;

/// `lines` moved by `by_ms`: later when it is more than nothing, earlier when
/// less (a line can not start before the song does). For lyrics that run a
/// little early or late against the song.
pub fn shifted(lines: &[Line], by_ms: i64) -> Vec<Line> {
    lines
        .iter()
        .map(|line| Line { at_ms: line.at_ms.saturating_add_signed(by_ms), text: line.text.clone() })
        .collect()
}

/// A nudge added to one already made, kept within [`MAX_NUDGE_MS`] either way.
pub fn nudged(offset_ms: i64, by_ms: i64) -> i64 {
    offset_ms.saturating_add(by_ms).clamp(-MAX_NUDGE_MS, MAX_NUDGE_MS)
}

/// The words a song's lyrics are remembered by when they are nudged: its
/// title, artist, album and length in seconds.
pub fn song_key(song: &Song) -> String {
    format!(
        "{}|{}|{}|{}",
        song.title.to_lowercase(),
        song.artist.to_lowercase(),
        song.album.to_lowercase(),
        song.duration_ms / 1000
    )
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
