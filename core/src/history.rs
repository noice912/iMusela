//! What was listened to: the app's own list of the songs it saw playing, for
//! Continue Playing. Names only; nothing from a service is kept.

use std::{fs, io, path::Path};

use serde::{Deserialize, Serialize};

/// How many songs are kept, newest first.
pub const MOST_KEPT: usize = 30;
/// How long a song must have played to count as listened to.
pub const LISTENED_MS: u64 = 15_000;
/// The longest a name read from the file may be.
const MOST_NAME_CHARS: usize = 300;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Played {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// The system's id of the app it played in.
    pub app: String,
}

#[derive(Debug, Default)]
pub struct History {
    list: Vec<Played>,
    /// The song being watched until it has played long enough.
    watched: Option<Watched>,
}

#[derive(Debug)]
struct Watched {
    song: Played,
    /// How long it has played, up to `since`.
    played_ms: u64,
    /// When it was last seen, and whether it was moving then.
    since: u64,
    playing: bool,
    /// True once it is in the list, so it is not put there again.
    kept: bool,
}

impl History {
    /// Tells the history what is playing at `now_ms`: the song and whether it
    /// is moving, or `None`. True when the list changed.
    ///
    /// Nothing here runs by itself: a song joins the list the first time it is
    /// seen after it has played for long enough.
    pub fn see(&mut self, now_ms: u64, song: Option<(&Played, bool)>) -> bool {
        let same = matches!((&self.watched, song), (Some(watched), Some((song, _))) if watched.song == *song);
        if !same {
            self.watched = song.filter(|(song, _)| !song.title.trim().is_empty()).map(|(song, playing)| {
                Watched { song: song.clone(), played_ms: 0, since: now_ms, playing, kept: false }
            });
            return false;
        }
        let Some(watched) = self.watched.as_mut() else {
            return false;
        };
        // The time since it was last seen counts only if it was moving then.
        if watched.playing {
            watched.played_ms += now_ms.saturating_sub(watched.since);
        }
        watched.since = now_ms;
        watched.playing = song.is_some_and(|(_, playing)| playing);
        if watched.kept || watched.played_ms < LISTENED_MS {
            return false;
        }
        watched.kept = true;
        let song = watched.song.clone();
        self.list.retain(|known| *known != song);
        self.list.insert(0, song);
        self.list.truncate(MOST_KEPT);
        true
    }

    /// The songs listened to, newest first.
    pub fn list(&self) -> &[Played] {
        &self.list
    }
}

/// Reads the history from `path`. Never fails: a missing or broken file gives
/// an empty list, and one with too much in it is cut down.
pub fn load(path: &Path) -> History {
    let list: Vec<Played> = fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let short = |name: String| name.chars().take(MOST_NAME_CHARS).collect::<String>();
    let list = list
        .into_iter()
        .take(MOST_KEPT)
        .map(|song| Played {
            title: short(song.title),
            artist: short(song.artist),
            album: short(song.album),
            app: short(song.app),
        })
        .collect();
    History { list, watched: None }
}

pub fn save(path: &Path, history: &History) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(&history.list)?)
}
