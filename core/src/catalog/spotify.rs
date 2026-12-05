//! Songs from Spotify's own catalogue, through the app's search server (see
//! `search-server/`), which runs Spotify's search with the app's key so nobody
//! signs in. Only what the user typed is sent, and only songs come back.

use serde_json::Value;

use super::FoundSong;
use crate::net::Web;

/// The most songs taken from one answer: Spotify's own limit.
pub const MOST_SONGS: usize = 10;
const MOST_NAME_CHARS: usize = 200;
const MOST_ANSWER_BYTES: u64 = 256 * 1024;
const MOST_SEARCH_CHARS: usize = 200;
/// Spotify's ids are 22 letters and digits.
const ID_CHARS: usize = 22;

/// Whether `id` is a Spotify id: 22 plain letters and digits, nothing else.
pub fn is_spotify_id(id: &str) -> bool {
    id.len() == ID_CHARS && id.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Whether `url` is a picture on Spotify's picture server. Covers are shown by
/// the app's pages, so an answer must not be able to point them anywhere else.
pub fn is_spotify_picture(url: &str) -> bool {
    url.strip_prefix("https://i.scdn.co/image/")
        .is_some_and(|rest| !rest.is_empty() && rest.len() <= 100 && rest.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// The songs in the search server's answer, in its order; `None` when the
/// answer is not the server's (not set up, an error page).
pub fn songs_from_server(body: &str) -> Option<Vec<FoundSong>> {
    let answer: Value = serde_json::from_str(body).ok()?;
    let entries = answer.get("songs")?.as_array()?;
    let mut songs = Vec::new();
    for entry in entries {
        let text = |name: &str| {
            entry.get(name).and_then(Value::as_str).unwrap_or("").trim().chars().take(MOST_NAME_CHARS).collect::<String>()
        };
        let id = text("id");
        let title = text("title");
        if !is_spotify_id(&id) || title.is_empty() {
            continue;
        }
        let cover = text("cover");
        songs.push(FoundSong {
            title,
            artist: text("artist"),
            album: text("album"),
            page: String::new(),
            cover_url: if is_spotify_picture(&cover) { cover } else { String::new() },
            spotify_id: Some(id),
            explicit: entry.get("explicit").and_then(Value::as_bool).unwrap_or(false),
        });
        if songs.len() == MOST_SONGS {
            break;
        }
    }
    Some(songs)
}

/// Spotify's song search, through the search server at `server`.
pub struct SpotifySearch {
    web: Web,
    server: String,
}

impl SpotifySearch {
    pub fn new(server: &str) -> SpotifySearch {
        SpotifySearch { web: Web::new(), server: server.trim_end_matches('/').to_string() }
    }

    /// Songs matching what the user typed. Only those words are sent.
    pub fn songs(&self, words: &str) -> Result<Vec<FoundSong>, String> {
        let words: String = words.trim().chars().take(MOST_SEARCH_CHARS).collect();
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let body = self.web.text(&format!("{}/spotify/search", self.server), &[("q", &words)], MOST_ANSWER_BYTES)?;
        songs_from_server(&body).ok_or_else(|| "the search server did not answer with songs".to_string())
    }
}
