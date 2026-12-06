//! Albums from Apple's public music catalogue (the iTunes Search API), which
//! needs no key and no sign-in. Only the artist's name is sent.

use super::{album_id_from_json, album_songs_from_json, albums_from_json, is_apple_picture, songs_from_json, Album, Catalog, FoundSong};
use crate::net::Web;

const SEARCH: &str = "https://itunes.apple.com/search";
const LOOKUP: &str = "https://itunes.apple.com/lookup";
/// An answer of fifty albums is about a hundred thousand letters.
const MOST_ANSWER_BYTES: u64 = 2 * 1024 * 1024;
/// A cover at the size the app asks for is a few tens of thousands of bytes.
const MOST_COVER_BYTES: u64 = 1024 * 1024;

pub struct Itunes {
    web: Web,
}

impl Itunes {
    pub fn new() -> Itunes {
        Itunes { web: Web::new() }
    }
}

impl Itunes {
    /// Songs matching what the user typed. Only those words are sent.
    pub fn songs(&self, words: &str) -> Result<Vec<FoundSong>, String> {
        let words: String = words.trim().chars().take(MOST_SEARCH_CHARS).collect();
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let query =
            [("term", words.as_str()), ("media", "music"), ("entity", "song"), ("limit", "25")];
        let body = self.web.text(SEARCH, &query, MOST_ANSWER_BYTES)?;
        Ok(songs_from_json(&body))
    }

    /// The songs of the album called `title` by `artist`, in its order; none
    /// when the catalogue does not know it. Only the two names are sent.
    pub fn album_songs(&self, artist: &str, title: &str) -> Result<Vec<FoundSong>, String> {
        let words: String = format!("{} {}", artist.trim(), title.trim()).chars().take(MOST_SEARCH_CHARS).collect();
        if artist.trim().is_empty() || title.trim().is_empty() {
            return Ok(Vec::new());
        }
        let query = [("term", words.as_str()), ("media", "music"), ("entity", "album"), ("limit", "25")];
        let body = self.web.text(SEARCH, &query, MOST_ANSWER_BYTES)?;
        let Some(id) = album_id_from_json(&body, artist, title) else {
            return Ok(Vec::new());
        };
        let id = id.to_string();
        let query = [("id", id.as_str()), ("entity", "song"), ("limit", "200")];
        let body = self.web.text(LOOKUP, &query, MOST_ANSWER_BYTES)?;
        Ok(album_songs_from_json(&body))
    }
}

/// The most of what was typed that is sent.
const MOST_SEARCH_CHARS: usize = 200;

impl Default for Itunes {
    fn default() -> Self {
        Self::new()
    }
}

impl Catalog for Itunes {
    fn albums(&self, artist: &str) -> Result<Vec<Album>, String> {
        if artist.trim().is_empty() {
            return Ok(Vec::new());
        }
        let query = [
            ("term", artist),
            ("media", "music"),
            ("entity", "album"),
            ("attribute", "artistTerm"),
            ("limit", "50"),
        ];
        let body = self.web.text(SEARCH, &query, MOST_ANSWER_BYTES)?;
        Ok(albums_from_json(&body, artist))
    }

    fn cover(&self, url: &str) -> Result<Vec<u8>, String> {
        if !is_apple_picture(url) {
            return Err("not a cover address".to_string());
        }
        self.web.bytes(url, MOST_COVER_BYTES)
    }
}
