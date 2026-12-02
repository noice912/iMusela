//! The shared picture of what is playing and which session is followed. Pure: no clock, no OS.

use crate::media::{pick_followed, Session, Track};

pub struct State {
    sessions: Vec<Session>,
    user_choice: Option<String>,
    followed: Option<String>,
}

impl State {
    pub fn new(user_choice: Option<String>) -> State {
        State {
            sessions: Vec::new(),
            user_choice,
            followed: None,
        }
    }

    /// Stores the snapshot and re-picks. True when the followed source, its track
    /// or its playing flag changed; a position change alone is not a change.
    pub fn update(&mut self, sessions: Vec<Session>) -> bool {
        let before = self.followed().cloned();
        self.sessions = sessions;
        self.repick();
        let after = self.followed();
        !same_for_display(before.as_ref(), after)
    }

    pub fn followed(&self) -> Option<&Session> {
        let id = self.followed.as_deref()?;
        self.sessions.iter().find(|s| s.id == id)
    }

    pub fn user_choice(&self) -> Option<&str> {
        self.user_choice.as_deref()
    }

    pub fn sessions(&self) -> &[Session] {
        &self.sessions
    }

    /// True when the followed session changed.
    pub fn set_user_choice(&mut self, choice: Option<String>) -> bool {
        let before = self.followed().cloned();
        self.user_choice = choice;
        self.repick();
        !same_for_display(before.as_ref(), self.followed())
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
