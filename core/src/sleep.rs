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
pub const CHOICES: [SleepChoice; 7] = [
    SleepChoice::Off,
    SleepChoice::Minutes(15),
    SleepChoice::Minutes(30),
    SleepChoice::Minutes(45),
    SleepChoice::Minutes(60),
    SleepChoice::Minutes(120),
    SleepChoice::EndOfSong,
];

impl SleepChoice {
    /// How the tray names it.
    pub fn label(self) -> String {
        match self {
            SleepChoice::Off => "Off".into(),
            SleepChoice::Minutes(60) => "1 hour".into(),
            SleepChoice::Minutes(minutes) if minutes % 60 == 0 => format!("{} hours", minutes / 60),
            SleepChoice::Minutes(minutes) => format!("{minutes} minutes"),
            SleepChoice::EndOfSong => "At the end of this song".into(),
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
}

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
                (Some(waited), Some(song)) => waited != song,
                _ => false,
            },
        };
        if due {
            self.set(SleepChoice::Off, now_ms, None);
        }
        due
    }
}
