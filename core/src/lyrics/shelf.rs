//! The lyrics the app holds: those of the current song and nothing else.
//! It also says when to ask for lyrics, so that each song is asked about once
//! and an answer that comes back for a song that is no longer playing is dropped.

use super::{Line, Song};

/// What `Shelf::want` found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Want {
    /// Nothing changed.
    Same,
    /// There is no song any more; what was held is gone.
    Cleared,
    /// Another song: what was held is gone. Ask for its lyrics and hand the
    /// answer back with this ticket.
    Ask(u64),
}

#[derive(Debug, Default)]
pub struct Shelf {
    song: Option<Song>,
    lines: Vec<Line>,
    /// The ticket of the latest asking.
    ticket: u64,
    waiting: bool,
}

impl Shelf {
    pub fn new() -> Self {
        Self::default()
    }

    /// Says which song lyrics are wanted for now; `None` when for none.
    pub fn want(&mut self, song: Option<Song>) -> Want {
        if self.song == song {
            return Want::Same;
        }
        self.song = song;
        self.lines.clear();
        // A new ticket either way, so an answer still on its way is not taken.
        self.ticket += 1;
        self.waiting = self.song.is_some();
        if self.waiting {
            Want::Ask(self.ticket)
        } else {
            Want::Cleared
        }
    }

    /// Whether the answer for `ticket` is still waited for.
    pub fn still_wanted(&self, ticket: u64) -> bool {
        self.waiting && ticket == self.ticket
    }

    /// Takes the answer to an asking. False when it is no longer wanted.
    pub fn answer(&mut self, ticket: u64, lines: Vec<Line>) -> bool {
        if !self.still_wanted(ticket) {
            return false;
        }
        self.lines = lines;
        self.waiting = false;
        true
    }

    /// The song the shelf is for.
    pub fn song(&self) -> Option<&Song> {
        self.song.as_ref()
    }

    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    /// Whether an answer is still on its way.
    pub fn waiting(&self) -> bool {
        self.waiting
    }
}
