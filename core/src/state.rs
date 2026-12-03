//! The shared picture of what is playing, which session is followed, and whether
//! the app should be doing anything at all. Pure: no OS, and the time is passed in
//! (milliseconds on any clock that only moves forward).

use crate::media::{pick_followed, Session, Track};

/// How long after the music stops the app goes idle.
pub const IDLE_AFTER_MS: u64 = 10_000;

pub struct State {
    sessions: Vec<Session>,
    user_choice: Option<String>,
    followed: Option<String>,
    /// The last moment the followed session was known to be playing.
    last_played_ms: Option<u64>,
    /// The session that was playing then. A paused session is usually no
    /// longer followed, so this is how it is found again during a short pause.
    last_played_id: Option<String>,
}

impl State {
    pub fn new(user_choice: Option<String>) -> State {
        State {
            sessions: Vec::new(),
            user_choice,
            followed: None,
            last_played_ms: None,
            last_played_id: None,
        }
    }

    /// Stores the snapshot and re-picks. True when the followed source, its track
    /// or its playing flag changed; a position change alone is not a change.
    pub fn update(&mut self, sessions: Vec<Session>, now_ms: u64) -> bool {
        let before = self.followed().cloned();
        self.sessions = sessions;
        self.repick();
        self.note_playing(before.as_ref(), now_ms);
        let after = self.followed();
        !same_for_display(before.as_ref(), after)
    }

    pub fn followed(&self) -> Option<&Session> {
        let id = self.followed.as_deref()?;
        self.sessions.iter().find(|s| s.id == id)
    }

    /// The session the music comes from, or last came from: the followed one,
    /// else the one that played last if it is still there. Unlike `followed`
    /// it stays through a pause, however long.
    pub fn current(&self) -> Option<&Session> {
        self.followed().or_else(|| {
            let id = self.last_played_id.as_deref()?;
            self.sessions.iter().find(|session| session.id == id)
        })
    }

    pub fn user_choice(&self) -> Option<&str> {
        self.user_choice.as_deref()
    }

    pub fn sessions(&self) -> &[Session] {
        &self.sessions
    }

    /// True when the followed session changed.
    pub fn set_user_choice(&mut self, choice: Option<String>, now_ms: u64) -> bool {
        let before = self.followed().cloned();
        self.user_choice = choice;
        self.repick();
        self.note_playing(before.as_ref(), now_ms);
        !same_for_display(before.as_ref(), self.followed())
    }

    /// False once the followed session has not played for ten seconds (or never
    /// has). While false there should be no lights and no listening.
    pub fn is_active(&self, now_ms: u64) -> bool {
        self.followed_is_playing()
            || self
                .last_played_ms
                .is_some_and(|played| now_ms.saturating_sub(played) < IDLE_AFTER_MS)
    }

    /// The session whose audio should be listened to right now. It stays through
    /// a short pause, so resuming does not have to start the listening again.
    pub fn listen_to(&self, now_ms: u64) -> Option<&Session> {
        if !self.is_active(now_ms) {
            return None;
        }
        self.current()
    }

    /// When `is_active` will turn false if nothing else happens: the moment to
    /// look again. `None` while playing (no end in sight) or when nothing has played.
    pub fn idle_at(&self) -> Option<u64> {
        if self.followed_is_playing() {
            return None;
        }
        self.last_played_ms.map(|played| played + IDLE_AFTER_MS)
    }

    fn followed_is_playing(&self) -> bool {
        self.followed().is_some_and(|session| session.playing)
    }

    /// The ten seconds count from the moment the music was last known to play:
    /// now if it is playing, and also now if this very change is what stopped it.
    fn note_playing(&mut self, before: Option<&Session>, now_ms: u64) {
        if self.followed_is_playing() {
            self.last_played_ms = Some(now_ms);
            self.last_played_id = self.followed.clone();
        } else if before.is_some_and(|session| session.playing) {
            self.last_played_ms = Some(now_ms);
        }
    }

    fn repick(&mut self) {
        self.followed = pick_followed(
            &self.sessions,
            self.user_choice.as_deref(),
            self.followed.as_deref(),
        );
    }
}

fn same_for_display(a: Option<&Session>, b: Option<&Session>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.id == b.id && a.playing == b.playing && same_track(&a.track, &b.track),
        _ => false,
    }
}

/// Title, artist, album and whether there is artwork; not duration or the artwork bytes.
fn same_track(a: &Option<Track>, b: &Option<Track>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => {
            a.title == b.title
                && a.artist == b.artist
                && a.album == b.album
                && a.artwork.is_some() == b.artwork.is_some()
        }
        _ => false,
    }
}
