//! Lyrics from LRCLIB (lrclib.net), a free public collection of time-stamped
//! lyrics. One song is asked about at a time; only its title, artist, album
//! and length are sent. A deeper search asks up to three more times, with the
//! same details tidied up.

use serde_json::Value;

use super::{choose, choose_loosely, cleaned, lines_of, Candidate, Line, LyricsSource, Song};
use crate::net::Web;

const SITE: &str = "https://lrclib.net";
/// The most that is read of one answer. A cut-off answer reads as rubbish,
/// which means "no lyrics".
const MOST_BYTES: u64 = 2 * 1024 * 1024;

pub struct Lrclib {
    web: Web,
}

impl Lrclib {
    pub fn new() -> Lrclib {
        Lrclib { web: Web::new() }
    }

    /// The body of the answer; empty when LRCLIB says "not found".
    fn ask(&self, path: &str, query: &[(&str, &str)]) -> Result<String, String> {
        self.web.text(&format!("{SITE}{path}"), query, MOST_BYTES)
    }
}

impl Default for Lrclib {
    fn default() -> Self {
        Self::new()
    }
}

impl LyricsSource for Lrclib {
    fn find(&self, song: &Song, deeper: bool) -> Result<Vec<Line>, String> {
        // The exact song first.
        let mut found = self.exact(song)?;
        // Players often name a song a little differently, so look around too.
        if choose(song, &found).is_none() {
            let (title, artist) = search_terms(song);
            let list = self.ask("/api/search", &[("track_name", &title), ("artist_name", &artist)])?;
            found.extend(candidates_from_json(&list));
        }
        if let Some(chosen) = choose(song, &found) {
            return Ok(lines_of(chosen, song.duration_ms));
        }
        if !deeper {
            return Ok(Vec::new());
        }
        // Deeper: the song as YouTube names it tidied up, asked about exactly,
        // then in the words anyone would search with, then by its title alone.
        let clean = cleaned(song);
        if clean != *song {
            found.extend(self.exact(&clean)?);
        }
        let (title, artist) = search_terms(&clean);
        if choose_loosely(&clean, &found).is_none() {
            let words = format!("{artist} {title}");
            found.extend(candidates_from_json(&self.ask("/api/search", &[("q", words.trim())])?));
        }
        if choose_loosely(&clean, &found).is_none() {
            found.extend(candidates_from_json(&self.ask("/api/search", &[("track_name", &title)])?));
        }
        Ok(choose_loosely(&clean, &found)
            .map(|chosen| lines_of(chosen, song.duration_ms))
            .unwrap_or_default())
    }
}

impl Lrclib {
    /// LRCLIB's record for exactly this song, if it has one.
    fn exact(&self, song: &Song) -> Result<Vec<Candidate>, String> {
        let seconds = ((song.duration_ms + 500) / 1000).to_string();
        let answer = self.ask("/api/get", &[
            ("track_name", &song.title),
            ("artist_name", &song.artist),
            ("album_name", &song.album),
            ("duration", &seconds),
        ])?;
        Ok(candidates_from_json(&answer))
    }
}

/// What a search asks for: the title without what players add after it, and
/// the first artist of the credit.
pub fn search_terms(song: &Song) -> (String, String) {
    let mut title = String::new();
    let mut depth = 0usize;
    for c in song.title.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => title.push(c),
            _ => {}
        }
    }
    for marker in [" - ", " feat. ", " ft. ", " featuring "] {
        if let Some(at) = title.find(marker) {
            title.truncate(at);
        }
    }
    let title = match title.trim() {
        "" => song.title.trim().to_string(),
        bare => bare.to_string(),
    };
    let artist = song.artist.split(',').next().unwrap_or("").trim().to_string();
    (title, artist)
}

/// Reads one record or a list of records. Anything else gives nothing.
pub fn candidates_from_json(body: &str) -> Vec<Candidate> {
    match serde_json::from_str::<Value>(body) {
        Ok(Value::Array(records)) => records.iter().filter_map(candidate).collect(),
        Ok(record) => candidate(&record).into_iter().collect(),
        Err(_) => Vec::new(),
    }
}

fn candidate(record: &Value) -> Option<Candidate> {
    let text = |name: &str| record.get(name).and_then(Value::as_str).unwrap_or("").to_string();
    let title = text("trackName");
    if title.is_empty() {
        return None;
    }
    let seconds = record.get("duration").and_then(Value::as_f64).unwrap_or(0.0).max(0.0);
    Some(Candidate {
        title,
        artist: text("artistName"),
        album: text("albumName"),
        duration_ms: (seconds * 1000.0).round() as u64,
        synced: record.get("syncedLyrics").and_then(Value::as_str).map(str::to_string),
        plain: record.get("plainLyrics").and_then(Value::as_str).map(str::to_string),
    })
}
