//! The sleep timer: the music is paused after a while, or when the song ends.
//! Pure: the app tells it the time and the song, and pauses when it is due.

/// What the sleep timer is set to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SleepChoice {
    #[default]
    Off,
    /// Pause this many minutes from when it was chosen.
    Minutes(u32),
    /// Pause when the song playing now has ended (another one starts).
    EndOfSong,
}

/// The choices the tray offers, in order.
pub const CHOICES: [SleepChoice; 8] = [
    SleepChoice::Off,
    SleepChoice::Minutes(15),
    SleepChoice::Minutes(30),
    SleepChoice::Minutes(45),
    SleepChoice::Minutes(60),
    SleepChoice::Minutes(90),
    SleepChoice::Minutes(120),
    SleepChoice::EndOfSong,
];

/// How much "15 more minutes" adds to minutes running.
pub const MORE_MS: u64 = 15 * 60_000;

impl SleepChoice {
    /// How the tray names it.
    pub fn label(self) -> String {
        match self {
            SleepChoice::Off => "Off".into(),
            SleepChoice::Minutes(minutes) => {
                let (hours, rest) = (minutes / 60, minutes % 60);
                let hours_said = if hours == 1 { "1 hour".to_string() } else { format!("{hours} hours") };
                match (hours, rest) {
                    (0, _) => format!("{minutes} minutes"),
                    (_, 0) => hours_said,
                    _ => format!("{hours_said} {rest} minutes"),
                }
            }
            SleepChoice::EndOfSong => "At the end of this song".into(),
        }
    }

    /// The line the icon's tooltip adds while the timer is set.
    pub fn tooltip_line(self) -> Option<&'static str> {
        match self {
            SleepChoice::Off => None,
            SleepChoice::Minutes(_) => Some("Sleep timer on"),
            SleepChoice::EndOfSong => Some("Pausing after this song"),
        }
    }
}

#[derive(Debug, Default)]
pub struct SleepTimer {
    choice: SleepChoice,
    /// When minutes are due, in the app's milliseconds.
    at_ms: u64,
    /// The song whose end is waited for; `None` until one is seen.
    song: Option<String>,
    /// Where that song was when last heard: (position, at, playing), in
    /// milliseconds.
    heard: Option<(u64, u64, bool)>,
    /// The song started again from its end (the player repeats it).
    again: bool,
}

/// How near its end a song must have been, and how near its start it must be
/// now, to count as having played to the end and started again.
const REPEAT_EDGE_MS: u64 = 15_000;

impl SleepTimer {
    /// Sets the timer at `now_ms`, with `song` the one playing (for the end of
    /// the song). Choosing again starts it again; `Off` stops it.
    pub fn set(&mut self, choice: SleepChoice, now_ms: u64, song: Option<&str>) {
        self.choice = choice;
        self.at_ms = match choice {
            SleepChoice::Minutes(minutes) => now_ms + u64::from(minutes) * 60_000,
            _ => 0,
        };
        self.song = song.map(str::to_string);
        self.heard = None;
        self.again = false;
    }

    /// The player says the song is at `position_ms` of `length_ms` at
    /// `now_ms`. A song that goes from its last seconds back to its first has
    /// played to the end (a player repeating one song), which "at the end of
    /// this song" counts as its end.
    pub fn heard(&mut self, now_ms: u64, position_ms: u64, length_ms: Option<u64>, playing: bool) {
        if self.choice != SleepChoice::EndOfSong {
            return;
        }
        if let (Some((was, at, was_playing)), Some(length)) = (self.heard, length_ms) {
            // Where it would be now, had it played on.
            let was_now = if was_playing { was + now_ms.saturating_sub(at) } else { was };
            if length > 2 * REPEAT_EDGE_MS
                && was_now + REPEAT_EDGE_MS >= length
                && position_ms < REPEAT_EDGE_MS
            {
                self.again = true;
            }
        }
        self.heard = Some((position_ms, now_ms, playing));
    }

    /// Adds `by_ms` to minutes running (from now, if they were already due).
    /// False, and nothing changed, unless minutes were chosen.
    pub fn extend(&mut self, by_ms: u64, now_ms: u64) -> bool {
        if !matches!(self.choice, SleepChoice::Minutes(_)) {
            return false;
        }
        self.at_ms = self.at_ms.max(now_ms) + by_ms;
        true
    }

    pub fn choice(&self) -> SleepChoice {
        self.choice
    }

    /// How long until minutes are due; `None` unless minutes were chosen.
    pub fn left_ms(&self, now_ms: u64) -> Option<u64> {
        matches!(self.choice, SleepChoice::Minutes(_)).then(|| self.at_ms.saturating_sub(now_ms))
    }

    /// Whether the music should be paused now, with `song` the one playing
    /// (`None` between songs). True once: the timer is off after it.
    pub fn due(&mut self, now_ms: u64, song: Option<&str>) -> bool {
        let due = match self.choice {
            SleepChoice::Off => false,
            SleepChoice::Minutes(_) => now_ms >= self.at_ms,
            SleepChoice::EndOfSong => match (self.song.as_deref(), song) {
                // Chosen with nothing playing: the song that plays next is the one.
                (None, Some(song)) => {
                    self.song = Some(song.to_string());
                    false
                }
                (Some(waited), Some(song)) => waited != song || self.again,
                _ => false,
            },
        };
        if due {
            self.set(SleepChoice::Off, now_ms, None);
        }
        due
    }
}
