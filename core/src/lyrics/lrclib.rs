//! Lyrics from LRCLIB (lrclib.net), a free public collection of time-stamped
//! lyrics. One song is asked about at a time; only its title, artist, album
//! and length are sent.

use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;

use super::{choose, lrc, Candidate, Line, LyricsSource, Song};

const SITE: &str = "https://lrclib.net";
/// LRCLIB asks every program to say what it is. Nothing about the user.
const SENDER: &str = concat!("AppName/", env!("CARGO_PKG_VERSION"));
const PATIENCE: Duration = Duration::from_secs(8);
/// The most that is read of one answer. A cut-off answer reads as rubbish,
/// which means "no lyrics".
const MOST_BYTES: u64 = 2 * 1024 * 1024;

pub struct Lrclib {
    /// `None` when this computer's secure connections could not be set up.
    agent: Option<ureq::Agent>,
}

impl Lrclib {
    pub fn new() -> Lrclib {
        let agent = native_tls::TlsConnector::new().ok().map(|tls| {
            ureq::AgentBuilder::new()
                .tls_connector(Arc::new(tls))
                .timeout(PATIENCE)
                .user_agent(SENDER)
                .build()
        });
        Lrclib { agent }
    }

    /// The body of the answer; empty when LRCLIB says "not found".
    fn ask(&self, path: &str, query: &[(&str, &str)]) -> Result<String, String> {
        let agent = self.agent.as_ref().ok_or("secure connections are not available")?;
        let mut request = agent.get(&format!("{SITE}{path}"));
        for (name, value) in query {
            request = request.query(name, value);
        }
        match request.call() {
            Ok(answer) => {
                // An answer is a few thousand letters; anything huge is not lyrics.
                let mut body = String::new();
                answer
                    .into_reader()
                    .take(MOST_BYTES)
                    .read_to_string(&mut body)
                    .map_err(|err| err.to_string())?;
                Ok(body)
            }
            Err(ureq::Error::Status(404, _)) => Ok(String::new()),
            Err(err) => Err(err.to_string()),
        }
    }
}

impl Default for Lrclib {
    fn default() -> Self {
        Self::new()
    }
}

impl LyricsSource for Lrclib {
    fn find(&self, song: &Song) -> Result<Vec<Line>, String> {
        // The exact song first.
        let seconds = ((song.duration_ms + 500) / 1000).to_string();
        let exact = self.ask("/api/get", &[
            ("track_name", &song.title),
            ("artist_name", &song.artist),
            ("album_name", &song.album),
            ("duration", &seconds),
        ])?;
        let mut found = candidates_from_json(&exact);
        // Players often name a song a little differently, so look around too.
        if choose(song, &found).is_none() {
            let (title, artist) = search_terms(song);
            let list = self.ask("/api/search", &[("track_name", &title), ("artist_name", &artist)])?;
            found = candidates_from_json(&list);
        }
        Ok(choose(song, &found)
            .and_then(|candidate| candidate.synced.as_deref())
            .map(lrc::parse)
            .unwrap_or_default())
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
    })
}
