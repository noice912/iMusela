//! Asking for something once per key. Used for what is fetched when the song
//! changes: each key is asked about once, and an answer that comes back after
//! the key has changed is dropped.

/// What `want` found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Want {
    /// Nothing changed.
    Same,
    /// There is no key any more; what was held is gone.
    Cleared,
    /// Another key: what was held is gone. Ask, and hand the answer back with
    /// this ticket.
    Ask(u64),
}

#[derive(Debug)]
pub struct AskOnce<K, V> {
    key: Option<K>,
    value: V,
    /// The ticket of the latest asking.
    ticket: u64,
    waiting: bool,
}

impl<K: PartialEq, V: Default> AskOnce<K, V> {
    pub fn new() -> Self {
        AskOnce { key: None, value: V::default(), ticket: 0, waiting: false }
    }

    /// Says what is wanted now; `None` when nothing is.
    pub fn want(&mut self, key: Option<K>) -> Want {
        if self.key == key {
            return Want::Same;
        }
        self.key = key;
        self.value = V::default();
        // A new ticket either way, so an answer still on its way is not taken.
        self.ticket += 1;
        self.waiting = self.key.is_some();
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
    pub fn answer(&mut self, ticket: u64, value: V) -> bool {
        if !self.still_wanted(ticket) {
            return false;
        }
        self.value = value;
        self.waiting = false;
        true
    }

    pub fn key(&self) -> Option<&K> {
        self.key.as_ref()
    }

    pub fn value(&self) -> &V {
        &self.value
    }

    /// Whether an answer is still on its way.
    pub fn waiting(&self) -> bool {
        self.waiting
    }
}

impl<K: PartialEq, V: Default> Default for AskOnce<K, V> {
    fn default() -> Self {
        Self::new()
    }
}
