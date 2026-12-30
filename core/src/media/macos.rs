//! Music and Spotify on a Mac. macOS keeps its own "now playing" to Apple's
//! apps, so each player is asked through its scripting interface, which the
//! user allows once per player. Both also announce every change of song by
//! themselves; those announcements need no permission, so without it the song
//! is still known (but not its cover, nor always the place in it).

use std::collections::HashMap;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;

use super::{source_app_from_id, Command, CoverCache, MediaControl, MediaEvent, MediaSource, Session, Track};
use crate::mac::{self, Notice, MUSIC, SPOTIFY};
use crate::net::Web;

/// While something plays, how often the place in the song is asked again: a
/// jump within the song is not announced. Nothing is asked while nothing plays.
const LOOK_EVERY: Duration = Duration::from_secs(5);
/// Announcements come in twos and threes; the player has settled after this.
const SETTLE: Duration = Duration::from_millis(150);
/// A place this far from where the song should be by now is a jump.
const JUMP_MS: u64 = 1_500;
const MOST_COVER: u64 = 8 * 1024 * 1024;
/// How often a cover that is not there yet is looked for.
const COVER_TRIES: u8 = 3;
/// Between two fields of an answer; no song's name has it.
const FIELD: char = '\u{1f}';

pub struct MacMediaSource;

impl MacMediaSource {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        MacMediaSource
    }
}

impl MediaSource for MacMediaSource {
    fn sessions(&self) -> Vec<Session> {
        Reader::default().read()
    }

    fn subscribe(&self, tx: Sender<MediaEvent>) {
        let (notices, heard) = mpsc::channel();
        mac::watch(notices);
        std::thread::spawn(move || {
            let mut reader = Reader::default();
            let mut told: Option<Vec<Session>> = None;
            loop {
                let mut now = reader.read();
                loop {
                    if told.as_ref().map_or(true, |told| differ(told, &now)) {
                        if tx.send(MediaEvent::Changed(now.clone())).is_err() {
                            return;
                        }
                        told = Some(now.clone());
                    }
                    // The words go first; the cover follows when it is here.
                    if !reader.fetch_covers(&mut now) {
                        break;
                    }
                }
                if !wait(&heard, &mut reader, now.iter().any(|session| session.playing)) {
                    return;
                }
            }
        });
    }
}

/// Sleeps until a player may have something new to say. False at the end.
fn wait(heard: &mpsc::Receiver<Notice>, reader: &mut Reader, playing: bool) -> bool {
    loop {
        let notice = if playing {
            match heard.recv_timeout(LOOK_EVERY) {
                Ok(notice) => notice,
                Err(RecvTimeoutError::Timeout) => return true,
                Err(RecvTimeoutError::Disconnected) => return false,
            }
        } else {
            match heard.recv() {
                Ok(notice) => notice,
                Err(_) => return false,
            }
        };
        if reader.note(notice) {
            std::thread::sleep(SETTLE);
            while let Ok(notice) = heard.try_recv() {
                reader.note(notice);
            }
            return true;
        }
    }
}

/// What a player says of itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    pub playing: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: Option<u64>,
    /// `None` when it did not say.
    pub position_ms: Option<u64>,
    /// Where its cover is, for a player that gives an address.
    pub cover_url: String,
}

#[derive(Default)]
struct Reader {
    /// What each player last announced, and when.
    announced: HashMap<String, (Said, u64)>,
    covers: CoverCache,
    /// The song each player's cover was last looked for, and how often.
    tried: HashMap<String, (String, u8)>,
    /// Where the song's cover is, by player.
    cover_urls: HashMap<String, String>,
}

impl Reader {
    /// Remembers what the notice said. True when the players should be asked.
    fn note(&mut self, notice: Notice) -> bool {
        match notice {
            Notice::Player(id, json) => {
                match announced(&json) {
                    Some(said) => self.announced.insert(id, (said, wall_ms())),
                    None => self.announced.remove(&id),
                };
                true
            }
            Notice::App(id) => {
                let player = id == MUSIC || id == SPOTIFY;
                if player && mac::pid(&id).is_none() {
                    self.announced.remove(&id);
                }
                player
            }
            Notice::Woke => true,
            Notice::Power | Notice::Front => false,
        }
    }

    fn read(&mut self) -> Vec<Session> {
        let mut sessions = Vec::new();
        for id in [MUSIC, SPOTIFY] {
            // Asked only while it runs: a question must never start it.
            if mac::pid(id).is_none() {
                continue;
            }
            let (said, at) = match mac::script(&question(id)) {
                Ok(answer) => match answered(&answer) {
                    Some(said) => (said, wall_ms()),
                    None => continue,
                },
                Err(error) => match self.announced.get(id) {
                    Some((said, at)) => (said.clone(), *at),
                    None => {
                        if !mac::is_refusal(&error) {
                            eprintln!("could not ask {id} what plays: {error}");
                        }
                        continue;
                    }
                },
            };
            self.cover_urls.insert(id.to_string(), said.cover_url.clone());
            sessions.push(session(id, said, at));
        }
        for session in &mut sessions {
            let song = song_of(session);
            let kept = self.covers.get_or_read(&session.id, &song, || None);
            if let Some(track) = session.track.as_mut() {
                track.artwork = kept;
            }
        }
        sessions
    }

    /// Looks for the covers still missing. True when one was found.
    fn fetch_covers(&mut self, sessions: &mut [Session]) -> bool {
        let mut found = false;
        for session in sessions.iter_mut() {
            let song = song_of(session);
            let missing = session.track.as_ref().is_some_and(|track| track.artwork.is_none());
            let tried = self.tried.entry(session.id.clone()).or_default();
            if tried.0 != song {
                *tried = (song.clone(), 0);
            }
            if !missing || tried.1 >= COVER_TRIES {
                continue;
            }
            tried.1 += 1;
            let url = self.cover_urls.get(&session.id).cloned().unwrap_or_default();
            let id = session.id.clone();
            let cover = self.covers.get_or_read(&session.id, &song, || cover(&id, &url));
            if let (Some(track), Some(cover)) = (session.track.as_mut(), cover) {
                track.artwork = Some(cover);
                found = true;
            }
        }
        found
    }
}

fn song_of(session: &Session) -> String {
    session.track.as_ref().map(|t| format!("{}\n{}\n{}", t.title, t.artist, t.album)).unwrap_or_default()
}

fn session(id: &str, said: Said, at: u64) -> Session {
    Session {
        id: id.to_string(),
        app: source_app_from_id(id),
        playing: said.playing,
        position_ms: said.position_ms.unwrap_or(0),
        position_stamp_ms: said.position_ms.map(|_| at),
        track: Some(Track {
            title: said.title,
            artist: said.artist,
            album: said.album,
            duration_ms: said.duration_ms,
            artwork: None,
        }),
    }
}

/// Whether `now` is news after `told`: another song, a cover, playing or
/// paused, or a jump within the song. A song simply going on is not.
pub fn differ(told: &[Session], now: &[Session]) -> bool {
    told.len() != now.len()
        || told.iter().zip(now).any(|(old, new)| {
            if old.id != new.id || old.playing != new.playing || old.track != new.track {
                return true;
            }
            match (old.position_stamp_ms, new.position_stamp_ms) {
                (Some(before), Some(after)) => {
                    let gone_on = if old.playing { after.saturating_sub(before) } else { 0 };
                    (old.position_ms + gone_on).abs_diff(new.position_ms) > JUMP_MS
                }
                (before, after) => before != after,
            }
        })
}

/// The script that asks `id` for its song: playing, title, artist, album,
/// length, place (both in milliseconds) and cover address, on one line.
fn question(id: &str) -> String {
    // Spotify gives the length in milliseconds, Music in seconds.
    let (length, cover) = if id == SPOTIFY {
        ("(duration of t) as integer", "artwork url of t")
    } else {
        ("((duration of t) * 1000) as integer", "\"\"")
    };
    // Whole numbers only: a number with a comma or a point is written the
    // way the user's language does.
    format!(
        r#"if application id "{id}" is not running then return ""
tell application id "{id}"
    set s to player state
    if s is stopped then return ""
    set f to character id 31
    set playingNow to "0"
    if s is playing then set playingNow to "1"
    set t to current track
    set songLength to ""
    try
        set songLength to ({length}) as text
    end try
    set songPlace to ""
    try
        set songPlace to ((player position * 1000) as integer) as text
    end try
    set songCover to ""
    try
        set songCover to {cover}
    end try
    if songCover is missing value then set songCover to ""
    return playingNow & f & (name of t) & f & (artist of t) & f & (album of t) & f & songLength & f & songPlace & f & songCover
end tell"#
    )
}

/// Reads the answer to [`question`]. `None` when nothing is playing or paused.
pub fn answered(answer: &str) -> Option<Said> {
    let mut fields = answer.split(FIELD);
    let playing = match fields.next()? {
        "1" => true,
        "0" => false,
        _ => return None,
    };
    let mut next = || fields.next().unwrap_or_default().trim().to_string();
    let said = Said {
        playing,
        title: next(),
        artist: next(),
        album: next(),
        duration_ms: next().parse().ok().filter(|length| *length > 0),
        position_ms: next().parse().ok(),
        cover_url: next(),
    };
    (!said.title.is_empty()).then_some(said)
}

/// Reads what a player announced (its own words, as JSON). `None` when it stopped.
pub fn announced(json: &str) -> Option<Said> {
    let value: Value = serde_json::from_str(json).ok()?;
    let text = |key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let whole = |key: &str| value.get(key).and_then(Value::as_f64).filter(|n| *n > 0.0).map(|n| n as u64);
    let playing = match text("Player State").as_str() {
        "Playing" => true,
        "Paused" => false,
        _ => return None,
    };
    let said = Said {
        playing,
        title: text("Name"),
        artist: text("Artist"),
        album: text("Album"),
        // Music calls the length "Total Time", Spotify "Duration".
        duration_ms: whole("Total Time").or_else(|| whole("Duration")),
        position_ms: value.get("Playback Position").and_then(Value::as_f64).filter(|s| *s >= 0.0).map(|s| (s * 1000.0) as u64),
        cover_url: String::new(),
    };
    (!said.title.is_empty()).then_some(said)
}

fn cover(id: &str, url: &str) -> Option<Vec<u8>> {
    if id == SPOTIFY {
        // Only from where Spotify keeps its covers.
        return url
            .starts_with("https://i.scdn.co/image/")
            .then(|| Web::new().bytes(url, MOST_COVER).ok())
            .flatten()
            .filter(|bytes| !bytes.is_empty());
    }
    let script = format!(
        r#"if application id "{MUSIC}" is not running then return ""
tell application id "{MUSIC}"
    if (count of artworks of current track) is 0 then return ""
    return raw data of artwork 1 of current track
end tell"#
    );
    picture(&mac::script(&script).ok()?)
}

/// The bytes in AppleScript's way of writing data: `«data tdtaFFD8FF…»`.
pub fn picture(answer: &str) -> Option<Vec<u8>> {
    let hex = answer.trim().strip_prefix("«data ")?.strip_suffix('»')?.get(4..)?;
    if hex.is_empty() || hex.len() % 2 != 0 || hex.len() as u64 / 2 > MOST_COVER {
        return None;
    }
    let digit = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    hex.as_bytes().chunks(2).map(|pair| Some(digit(pair[0])? << 4 | digit(pair[1])?)).collect()
}

fn wall_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub struct MacMediaControl;

impl MediaControl for MacMediaControl {
    fn send(&self, session_id: &str, command: Command) -> Result<(), String> {
        tell(session_id, &press(command))
    }
}

/// The player's own words for a button.
pub fn press(command: Command) -> String {
    match command {
        Command::Play => "play".into(),
        Command::Pause => "pause".into(),
        Command::Toggle => "playpause".into(),
        Command::Next => "next track".into(),
        Command::Previous => "previous track".into(),
        // In seconds; a fraction written as a division reads the same in
        // every language.
        Command::Seek(at) => format!("set player position to ({at} / 1000)"),
    }
}

/// Tells a player that runs to do something.
fn tell(id: &str, what: &str) -> Result<(), String> {
    if id != MUSIC && id != SPOTIFY {
        return Err("this app has no buttons iMusela can press on a Mac".into());
    }
    if mac::pid(id).is_none() {
        return Err("the player is not running".into());
    }
    mac::script(&format!(
        "if application id \"{id}\" is running then\ntell application id \"{id}\" to {what}\nend if"
    ))
    .map(|_| ())
}

/// Plays a song in Spotify by its link (`spotify:track:…`), starting Spotify
/// if need be: the user asked for it.
pub fn play_in_spotify(link: &str) -> Result<(), String> {
    if !link.starts_with("spotify:") || !crate::open::may_open(link) {
        return Err("not a link this app opens".into());
    }
    mac::script(&format!("tell application id \"{SPOTIFY}\" to play track \"{link}\"")).map(|_| ())
}

/// How loud each player was before iMusela muted it.
static BEFORE: Mutex<Option<HashMap<String, u8>>> = Mutex::new(None);

/// The player's own volume, 0 to 100; `None` when it does not run.
pub(crate) fn volume(id: &str) -> Result<Option<u8>, String> {
    if (id != MUSIC && id != SPOTIFY) || mac::pid(id).is_none() {
        return Ok(None);
    }
    let answer = mac::script(&format!(
        "if application id \"{id}\" is running then\ntell application id \"{id}\" to return (sound volume as integer) as text\nend if"
    ))?;
    Ok(answer.trim().parse::<u8>().ok().map(|level| level.min(100)))
}

pub(crate) fn set_volume(id: &str, level: u8) -> Result<(), String> {
    tell(id, &format!("set sound volume to {}", level.min(100)))
}

pub(crate) fn remember_volume(id: &str, level: u8) {
    if let Ok(mut before) = BEFORE.lock() {
        before.get_or_insert_with(HashMap::new).insert(id.to_string(), level);
    }
}

pub(crate) fn remembered_volume(id: &str) -> Option<u8> {
    BEFORE.lock().ok()?.as_ref()?.get(id).copied()
}
