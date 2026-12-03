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

/// How often one song may be asked about. Players often give a song's title
/// first and its length a moment later, which is worth asking again for; a
/// length that keeps changing, as a live stream's does, is not worth more.
const MOST_ASKINGS: u8 = 3;

#[derive(Debug, Default)]
pub struct Shelf {
    song: Option<Song>,
    lines: Vec<Line>,
    /// The ticket of the latest asking.
    ticket: u64,
    waiting: bool,
    /// How many times the current song has been asked about.
    askings: u8,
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
        if song.as_ref().is_some_and(|song| self.is_for(song)) {
            // The same song with another length. Lyrics already found stay.
            if !self.lines.is_empty() || self.askings >= MOST_ASKINGS {
                return Want::Same;
            }
            self.askings += 1;
        } else {
            self.askings = 1;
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

    /// Whether the shelf is for this song, whatever length the player gives it.
    pub fn is_for(&self, song: &Song) -> bool {
        self.song.as_ref().is_some_and(|held| {
            held.title == song.title && held.artist == song.artist && held.album == song.album
        })
    }

    /// The song the shelf is for, as it was last asked about.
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
