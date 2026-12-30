//! What the browser extension tells the app, and what the app asks of it.
//! Pure: the pipe and the host program are elsewhere.

use std::io::{self, ErrorKind, Read, Write};

use serde_json::{json, Value};

use crate::media::{Command, Session, SourceApp};
use crate::open::encoded;

#[cfg(windows)]
pub mod windows;
/// This system's private channel between the app and the host program; a Mac
/// build adds `macos.rs` with the same names.
#[cfg(windows)]
pub use windows::{register, unregister, Door, Listener, Pipe, MAIN};
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "macos")]
pub use macos::{register, unregister, Door, Listener, Pipe, MAIN};

/// The name browsers know the host program by.
pub const HOST_NAME: &str = "dev.appname.companion";

/// The extension that may talk to the host; fixed by the key in its manifest.
pub const EXTENSION_ID: &str = "mmceoimafpimmcdbhjllnkchpoojgggi";

/// The largest message taken from the extension.
pub const MOST_FRAME_BYTES: usize = 64 * 1024;

/// The longest name kept from a page.
const MOST_NAME_CHARS: usize = 300;

/// The fewest letters a song's title needs to be found inside a page's
/// title: a shorter one ("A") would be found in almost any.
const FEWEST_LETTERS_INSIDE: usize = 3;

/// The longest song believed: a day.
const MOST_SONG_MS: u64 = 24 * 60 * 60 * 1000;

/// A music site the extension knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    YoutubeMusic,
    SoundCloud,
    AmazonMusic,
    Bandcamp,
}

const SITES: [Site; 4] = [Site::YoutubeMusic, Site::SoundCloud, Site::AmazonMusic, Site::Bandcamp];

impl Site {
    pub fn from_key(key: &str) -> Option<Site> {
        SITES.into_iter().find(|site| site.key() == key)
    }

    pub fn from_name(name: &str) -> Option<Site> {
        SITES.into_iter().find(|site| site.name() == name)
    }

    /// The word the extension uses for the site.
    pub fn key(self) -> &'static str {
        match self {
            Site::YoutubeMusic => "youtube-music",
            Site::SoundCloud => "soundcloud",
            Site::AmazonMusic => "amazon-music",
            Site::Bandcamp => "bandcamp",
        }
    }

    /// The name people know the site by.
    pub fn name(self) -> &'static str {
        match self {
            Site::YoutubeMusic => "YouTube Music",
            Site::SoundCloud => "SoundCloud",
            Site::AmazonMusic => "Amazon Music",
            Site::Bandcamp => "Bandcamp",
        }
    }

    /// The address of the site's own search for `words`.
    pub fn search_url(self, words: &str) -> String {
        let words = encoded(words);
        match self {
            Site::YoutubeMusic => format!("https://music.youtube.com/search?q={words}"),
            Site::SoundCloud => format!("https://soundcloud.com/search?q={words}"),
            Site::AmazonMusic => format!("https://music.amazon.com/search/{words}"),
            Site::Bandcamp => format!("https://bandcamp.com/search?q={words}"),
        }
    }

    /// The address of the site's own search for songs (tracks) only.
    pub fn tracks_url(self, words: &str) -> String {
        match self {
            Site::SoundCloud => format!("https://soundcloud.com/search/sounds?q={}", encoded(words)),
            Site::Bandcamp => format!("https://bandcamp.com/search?q={}&item_type=t", encoded(words)),
            _ => self.search_url(words),
        }
    }
}

/// What a tab says is playing in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub site: Site,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: Option<u64>,
    /// `None` when the site could not say where in the song it is.
    pub position_ms: Option<u64>,
    pub playing: bool,
    /// When the report arrived, in milliseconds since 1970.
    pub stamp_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    Now(Report),
    /// The tab stopped being a player (closed, or went somewhere else).
    Gone,
}

/// Reads one message from the extension, received at `stamp_ms`. Anything
/// that is not in the expected shape gives `None`.
pub fn parse(bytes: &[u8], stamp_ms: u64) -> Option<Message> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    let fields = value.as_object()?;
    match fields.get("type")?.as_str()? {
        "gone" => Some(Message::Gone),
        "now" => {
            let site = Site::from_key(fields.get("site")?.as_str()?)?;
            let title = name(fields.get("title"));
            if title.is_empty() {
                return None;
            }
            let duration_ms = fields
                .get("duration_ms")
                .and_then(Value::as_u64)
                .filter(|&length| length > 0 && length <= MOST_SONG_MS);
            let mut position_ms = fields
                .get("position_ms")
                .and_then(Value::as_u64)
                .filter(|&position| position <= MOST_SONG_MS);
            if let (Some(position), Some(length)) = (position_ms, duration_ms) {
                position_ms = Some(position.min(length));
            }
            Some(Message::Now(Report {
                site,
                title,
                artist: name(fields.get("artist")),
                album: name(fields.get("album")),
                duration_ms,
                position_ms,
                playing: fields.get("playing").and_then(Value::as_bool).unwrap_or(false),
                stamp_ms,
            }))
        }
        _ => None,
    }
}

/// A name from a page: trimmed and cut to size. Not text gives nothing.
fn name(value: Option<&Value>) -> String {
    value
        .and_then(Value::as_str)
        .map(|text| text.trim().chars().take(MOST_NAME_CHARS).collect())
        .unwrap_or_default()
}

/// Reads one message: four bytes of length (low byte first), then that many
/// bytes. `None` at a clean end. A message over the cap is read past and
/// comes back empty, so the next one is still read.
pub fn read_frame(from: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
    let mut length = [0u8; 4];
    let mut got = 0;
    while got < length.len() {
        match from.read(&mut length[got..]) {
            Ok(0) if got == 0 => return Ok(None),
            Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
            Ok(count) => got += count,
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    let length = u32::from_le_bytes(length) as u64;
    if length > MOST_FRAME_BYTES as u64 {
        let skipped = io::copy(&mut from.take(length), &mut io::sink())?;
        if skipped < length {
            return Err(ErrorKind::UnexpectedEof.into());
        }
        return Ok(Some(Vec::new()));
    }
    let mut body = vec![0; length as usize];
    from.read_exact(&mut body)?;
    Ok(Some(body))
}

/// Writes one message with its length in front, in one go.
pub fn write_frame(to: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    let length = u32::try_from(bytes.len()).map_err(|_| ErrorKind::InvalidInput)?;
    let mut whole = Vec::with_capacity(4 + bytes.len());
    whole.extend_from_slice(&length.to_le_bytes());
    whole.extend_from_slice(bytes);
    to.write_all(&whole)?;
    to.flush()
}

/// Folds what the tab says into the browser's own session: the one whose
/// song has the same title. The session keeps its id, its buttons and its
/// cover; it gains the site's name, the album, the length and the position.
///
/// A site that does not name the song to the browser leaves the browser
/// showing the page's title ("▶︎ Shy Occult | Burial"). With no session of
/// the same title, one whose title holds the song's is taken, and is given
/// the song's own title and artist.
pub fn merge(mut sessions: Vec<Session>, report: Option<&Report>) -> Vec<Session> {
    let Some(report) = report else {
        return sessions;
    };
    let wanted = loose(&report.title);
    let title_of = |session: &Session| {
        matches!(session.app, SourceApp::Browser(_))
            .then(|| session.track.as_ref().map(|track| loose(&track.title)))
            .flatten()
    };
    let same = sessions.iter().position(|session| title_of(session).is_some_and(|title| title == wanted));
    let holding = || {
        (wanted.chars().count() >= FEWEST_LETTERS_INSIDE)
            .then(|| sessions.iter().position(|session| title_of(session).is_some_and(|title| title.contains(&wanted))))
            .flatten()
    };
    let (index, renamed) = match same {
        Some(index) => (Some(index), false),
        None => (holding(), true),
    };
    if let Some(tab) = index.map(|index| &mut sessions[index]) {
        tab.app = SourceApp::Browser(report.site.name().to_string());
        if let Some(track) = tab.track.as_mut() {
            if renamed {
                track.title = report.title.clone();
                if !report.artist.is_empty() {
                    track.artist = report.artist.clone();
                }
            }
            if !report.album.is_empty() {
                track.album = report.album.clone();
            }
            if report.duration_ms.is_some() {
                track.duration_ms = report.duration_ms;
            }
        }
        if let Some(position) = report.position_ms {
            tab.position_ms = position;
            tab.position_stamp_ms = Some(report.stamp_ms);
        }
    }
    sessions
}

/// The site's song as a session of its own, for a system that does not list
/// what browsers play (a Mac): the extension's word is all there is.
pub fn standing(report: &Report) -> Session {
    Session {
        id: format!("{HOST_NAME}.{}", report.site.key()),
        app: SourceApp::Browser(report.site.name().to_string()),
        track: Some(crate::media::Track {
            title: report.title.clone(),
            artist: report.artist.clone(),
            album: report.album.clone(),
            duration_ms: report.duration_ms,
            artwork: None,
        }),
        playing: report.playing,
        position_ms: report.position_ms.unwrap_or(0),
        position_stamp_ms: report.position_ms.map(|_| report.stamp_ms),
    }
}

/// The site behind a session that `standing` made.
pub fn standing_site(session_id: &str) -> Option<Site> {
    Site::from_key(session_id.strip_prefix(HOST_NAME)?.strip_prefix('.')?)
}

/// Asks the tab whose song the app has to press one of its player's buttons.
pub fn press_message(command: Command) -> String {
    let (name, position_ms) = match command {
        Command::Play => ("play", None),
        Command::Pause => ("pause", None),
        Command::Toggle => ("toggle", None),
        Command::Next => ("next", None),
        Command::Previous => ("previous", None),
        Command::Seek(at) => ("seek", Some(at)),
    };
    json!({ "type": "press", "name": name, "position_ms": position_ms }).to_string()
}

/// A title with case and spacing taken out of the comparison.
fn loose(title: &str) -> String {
    title.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Asks every music tab to say afresh what it is playing. Sent when the app
/// and the browser have just found each other.
pub const ASK: &str = r#"{"type":"ask"}"#;

/// The message that asks the extension to open the site's search for `words`.
/// Asks the browser to send the YouTube Music tab to the video `id`, which it
/// then plays. `None` for anything that is not a video's id.
pub fn watch_message(id: &str) -> Option<String> {
    let is_id = id.len() == 11 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    is_id.then(|| {
        json!({ "type": "play", "site": Site::YoutubeMusic.key(), "url": format!("https://music.youtube.com/watch?v={id}") })
            .to_string()
    })
}

/// Asks the browser to open `site`'s search for songs matching `words` and to
/// play the first one, where the extension knows how (SoundCloud).
pub fn play_first_message(site: Site, words: &str) -> String {
    json!({ "type": "open", "site": site.key(), "url": site.tracks_url(words), "first": true }).to_string()
}

pub fn search_message(site: Site, words: &str) -> String {
    json!({ "type": "open", "site": site.key(), "url": site.search_url(words) }).to_string()
}

/// What tells a browser where the host program is and who may start it.
pub fn host_manifest(host_path: &str) -> String {
    json!({
        "name": HOST_NAME,
        "description": "Tells the iMusela desktop app what a music tab is playing.",
        "path": host_path,
        "type": "stdio",
        "allowed_origins": [format!("chrome-extension://{EXTENSION_ID}/")],
    })
    .to_string()
}
