//! An artist's albums, for the cover flow. They come from a public music
//! catalogue; this file is the part that makes sense of an answer, and holds
//! no network code.

pub mod itunes;
pub mod spotify;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::words::{letters_and_digits, without_brackets};

/// The most albums taken from one answer, and the longest a title may be.
/// The answer comes from the internet, so neither is left open.
const MOST_ALBUMS: usize = 100;
const MOST_TITLE_CHARS: usize = 200;

/// Words that mark the part of a title after a dash as naming an edition.
const EDITION_WORDS: [&str; 8] =
    ["edition", "version", "deluxe", "remaster", "expanded", "anniversary", "bonus", "complete"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Album {
    pub title: String,
    pub year: Option<u16>,
    /// Where a small picture of the cover is; see `bigger_cover`.
    pub cover_url: String,
}

/// A song found by searching.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FoundSong {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// The song's page in Apple Music.
    pub page: String,
    /// A small picture of the cover; empty when there is none to trust.
    pub cover_url: String,
    /// The song's own id in Spotify, when it was found there.
    pub spotify_id: Option<String>,
    /// Marked explicit by the catalogue (left out of search in safe mode).
    pub explicit: bool,
}

/// The most songs taken from one answer.
pub const MOST_SONGS: usize = 25;

/// The most songs taken from an album: enough for a long deluxe edition.
pub const MOST_ALBUM_SONGS: usize = 100;

/// The entries of a catalogue answer; none for an answer that makes no sense.
fn results(body: &str) -> Vec<Value> {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|mut answer| answer.get_mut("results").map(Value::take))
        .and_then(|results| match results {
            Value::Array(entries) => Some(entries),
            _ => None,
        })
        .unwrap_or_default()
}

/// One entry of an answer as a song, if it is one with a page to open.
fn found_song(entry: &Value) -> Option<FoundSong> {
    let text = |name: &str| entry.get(name).and_then(Value::as_str).unwrap_or("").trim();
    let short = |name: &str| text(name).chars().take(MOST_TITLE_CHARS).collect::<String>();
    let page = text("trackViewUrl");
    if text("kind") != "song" || text("trackName").is_empty() || !is_apple_music_page(page) {
        return None;
    }
    let cover = text("artworkUrl100");
    Some(FoundSong {
        title: short("trackName"),
        artist: short("artistName"),
        album: short("collectionName"),
        page: page.to_string(),
        cover_url: if is_apple_picture(cover) { cover.to_string() } else { String::new() },
        spotify_id: None,
        explicit: text("trackExplicitness") == "explicit",
    })
}

/// The songs in a catalogue answer, in the order they came.
pub fn songs_from_json(body: &str) -> Vec<FoundSong> {
    results(body).iter().filter_map(found_song).take(MOST_SONGS).collect()
}

/// The catalogue's number for the album called `title` by `artist`, in an
/// answer of albums: the one named exactly so if there is one, else an edition
/// of it ("Deluxe", "Remastered").
pub fn album_id_from_json(body: &str, artist: &str, title: &str) -> Option<u64> {
    let wanted_artist = letters_and_digits(&artist.to_lowercase());
    let wanted = same_album_key(title);
    if wanted_artist.is_empty() || wanted.is_empty() {
        return None;
    }
    let albums: Vec<(String, u64)> = results(body)
        .iter()
        .filter(|entry| {
            let artist = entry.get("artistName").and_then(Value::as_str).unwrap_or("");
            letters_and_digits(&artist.to_lowercase()) == wanted_artist
        })
        .filter_map(|entry| {
            let name = entry.get("collectionName").and_then(Value::as_str)?.trim().to_string();
            let id = entry.get("collectionId").and_then(Value::as_u64)?;
            (same_album_key(&name) == wanted).then_some((name, id))
        })
        .collect();
    let exact = albums.iter().find(|(name, _)| name.to_lowercase() == title.trim().to_lowercase());
    exact.or(albums.first()).map(|(_, id)| *id)
}

/// The songs of an album, from the catalogue's answer for it, in the album's
/// order: by disc, then by track.
pub fn album_songs_from_json(body: &str) -> Vec<FoundSong> {
    let number = |entry: &Value, name: &str| entry.get(name).and_then(Value::as_u64).unwrap_or(u64::MAX);
    let mut songs: Vec<((u64, u64), FoundSong)> = results(body)
        .iter()
        .filter_map(|entry| Some(((number(entry, "discNumber"), number(entry, "trackNumber")), found_song(entry)?)))
        .take(MOST_ALBUM_SONGS)
        .collect();
    songs.sort_by_key(|(place, _)| *place);
    songs.into_iter().map(|(_, song)| song).collect()
}

/// Whether `url` is a secure address of a page in Apple Music, made of plain
/// characters only. Such an address is later handed to the Apple Music app, so
/// an answer must not be able to put anything else there.
pub fn is_apple_music_page(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://music.apple.com/") else {
        return false;
    };
    url.len() <= MOST_PAGE_CHARS && !rest.is_empty() && rest.chars().all(is_plain_in_a_page)
}

/// The longest a page's address may be.
const MOST_PAGE_CHARS: usize = 500;

/// The characters an Apple Music page's address is made of, after the host.
pub(crate) fn is_plain_in_a_page(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-._~/?&=%+,!".contains(c)
}

/// Somewhere albums and their covers come from.
pub trait Catalog {
    /// The artist's albums, or an empty list when none are known.
    fn albums(&self, artist: &str) -> Result<Vec<Album>, String>;
    /// The picture at `url`, as the bytes of an image file.
    fn cover(&self, url: &str) -> Result<Vec<u8>, String>;
}

/// The artist to look up for a song credited to `credit`: the first one named.
/// "A, B" and "A feat. B" give "A"; "A & B" is left whole, since it is as
/// often one band as two artists.
pub fn lead_artist(credit: &str) -> String {
    let lower = credit.to_lowercase();
    let mut end = credit.len();
    for marker in [",", " feat. ", " feat ", " ft. ", " featuring "] {
        if let Some(at) = lower.find(marker) {
            // Lower-casing can change how many bytes a letter takes; only cut
            // where the two still line up.
            if credit.is_char_boundary(at) {
                end = end.min(at);
            }
        }
    }
    credit[..end].trim().to_string()
}

/// The albums by `artist` in a catalogue answer: full albums only, each once
/// however many editions there are, in the order they came.
pub fn albums_from_json(body: &str, artist: &str) -> Vec<Album> {
    let wanted = letters_and_digits(&artist.to_lowercase());
    if wanted.is_empty() {
        return Vec::new();
    }
    let Ok(answer) = serde_json::from_str::<Value>(body) else {
        return Vec::new();
    };
    let Some(results) = answer.get("results").and_then(Value::as_array) else {
        return Vec::new();
    };

    let mut albums: Vec<(String, Album)> = Vec::new();
    for entry in results {
        let text = |name: &str| entry.get(name).and_then(Value::as_str).unwrap_or("");
        let title = text("collectionName").trim();
        if title.is_empty() || letters_and_digits(&text("artistName").to_lowercase()) != wanted {
            continue;
        }
        if title.ends_with(" - Single") || title.ends_with(" - EP") {
            continue;
        }
        let cover_url = text("artworkUrl100");
        if !is_apple_picture(cover_url) {
            continue;
        }
        let album = Album {
            title: title.chars().take(MOST_TITLE_CHARS).collect(),
            year: text("releaseDate").get(..4).and_then(|year| year.parse().ok()),
            cover_url: cover_url.to_string(),
        };
        let key = same_album_key(&album.title);
        match albums.iter().position(|(known, _)| *known == key) {
            // Of several editions the one with the plainest name is kept.
            Some(at) => {
                if album.title.chars().count() < albums[at].1.title.chars().count() {
                    albums[at].1 = album;
                }
            }
            None if albums.len() < MOST_ALBUMS => albums.push((key, album)),
            None => {}
        }
    }
    albums.into_iter().map(|(_, album)| album).collect()
}

/// Puts albums in order of year, oldest first (those without a year last),
/// keeps at most `most` of them and says which one is `current_album`.
/// The current album always stays in; without one, the newest are kept.
pub fn arrange(mut albums: Vec<Album>, current_album: &str, most: usize) -> (Vec<Album>, Option<usize>) {
    albums.sort_by_key(|album| album.year.unwrap_or(u16::MAX));
    let key = same_album_key(current_album);
    let current =
        albums.iter().position(|album| !key.is_empty() && same_album_key(&album.title) == key);

    let extra = albums.len().saturating_sub(most);
    // The window of `most` albums: around the current one, else at the newest end.
    let start = match current {
        Some(at) => at.saturating_sub(most / 2).min(extra),
        None => extra,
    };
    let kept: Vec<Album> = albums.into_iter().skip(start).take(most).collect();
    let current = current.map(|at| at - start).filter(|at| *at < kept.len());
    (kept, current)
}

/// The address of the same cover at `pixels` by `pixels`. An address in a
/// shape that is not known is returned as it is.
pub fn bigger_cover(url: &str, pixels: u32) -> String {
    match url.strip_suffix("100x100bb.jpg") {
        Some(start) => format!("{start}{pixels}x{pixels}bb.jpg"),
        None => url.to_string(),
    }
}

/// Whether `url` is a secure address on Apple's picture servers. Covers are
/// fetched by the app itself, so an answer must not be able to send it
/// anywhere else.
pub fn is_apple_picture(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    host.ends_with(".mzstatic.com")
        && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

/// What editions of one album have in common: the title without brackets,
/// without an edition named after a dash, in plain letters.
fn same_album_key(title: &str) -> String {
    let lower = title.to_lowercase();
    let mut cut = without_brackets(&lower);
    if let Some(at) = cut.find(" - ") {
        if EDITION_WORDS.iter().any(|word| cut[at..].contains(word)) {
            cut.truncate(at);
        }
    }
    let plain = letters_and_digits(&cut);
    if plain.is_empty() {
        letters_and_digits(&lower)
    } else {
        plain
    }
}
