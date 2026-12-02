//! Which displays have something full screen in front. The system only says
//! "a full-screen window opened" or "one closed", not where, so this works it
//! out from the window in front at that moment and remembers it per display.

/// The window in front when a notice arrives.
#[derive(Clone, Debug, PartialEq)]
pub struct Front {
    /// The id of the display it is on.
    pub display: String,
    pub window: isize,
    /// Whether it fills that display the way a game or a video does.
    pub covers: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Tracker {
    held: Vec<(String, isize)>,
}

impl Tracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes one notice from the system and returns the displays that now have
    /// something full screen. `front` is `None` when nothing that counts is in
    /// front (the desktop, the taskbar, one of this app's own windows).
    /// `still_covers(display, window)` says whether a window noted earlier is
    /// still there and still fills its display.
    pub fn notice(
        &mut self,
        opened: bool,
        front: Option<&Front>,
        still_covers: impl Fn(&str, isize) -> bool,
    ) -> Vec<String> {
        self.held.retain(|(display, window)| still_covers(display, *window));
        if let Some(front) = front {
            let held_here = |held: &(String, isize)| held.0 == front.display;
            if opened && front.covers {
                self.held.retain(|held| !held_here(held));
                self.held.push((front.display.clone(), front.window));
            } else if !opened {
                // The close was on this display unless the very window that
                // was noted is still in front and still fills it.
                let same = front.covers && self.held.iter().any(|held| held_here(held) && held.1 == front.window);
                if !same {
                    self.held.retain(|held| !held_here(held));
                }
            }
        }
        self.displays()
    }

    /// The displays with something full screen, in name order.
    pub fn displays(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.held.iter().map(|(id, _)| id.clone()).collect();
        ids.sort();
        ids
    }
}
