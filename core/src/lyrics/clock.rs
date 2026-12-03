//! Where the song is right now. Players say where they are only now and then
//! (Spotify about every five seconds, others only on play, pause and seek), so
//! the clock runs by itself between reports and is put right by each new one.

use crate::media::Session;

#[derive(Clone, Debug, Default)]
pub struct PlayClock {
    /// Which song the clock is for: the player, the title and the artist.
    song: Option<String>,
    /// The last report seen: the position and when the player gave it.
    report: Option<(u64, Option<u64>)>,
    /// The song was at `anchor_ms` when the app's clock read `anchor_at`.
    anchor_ms: u64,
    anchor_at: u64,
    playing: bool,
    duration_ms: Option<u64>,
}

impl PlayClock {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes in the followed session as the system last described it.
    /// `now_ms` is the app's own clock; `wall_ms` is the time of day in
    /// milliseconds since 1970, the count players stamp their reports with.
    /// Returns true when what a listener was told before no longer holds: the
    /// song started or stopped, jumped, or is another song.
    pub fn observe(&mut self, session: Option<&Session>, now_ms: u64, wall_ms: u64) -> bool {
        let Some(session) = session else {
            if !self.playing {
                return false;
            }
            self.anchor_ms = self.position(now_ms);
            self.anchor_at = now_ms;
            self.playing = false;
            return true;
        };

        let track = session.track.as_ref();
        let song = format!(
            "{}\u{0}{}\u{0}{}",
            session.id,
            track.map_or("", |t| t.title.as_str()),
            track.map_or("", |t| t.artist.as_str()),
        );
        let report = (session.position_ms, session.position_stamp_ms);
        let new_song = self.song.as_ref() != Some(&song);
        let new_report = self.report != Some(report);
        let toggled = self.playing != session.playing;

        if new_report {
            // A report of a playing song is already old when it arrives.
            let age = match session.position_stamp_ms {
                Some(stamp) if session.playing => wall_ms.saturating_sub(stamp),
                _ => 0,
            };
            self.anchor_ms = session.position_ms + age;
            self.anchor_at = now_ms;
        } else if new_song {
            // The title changed but the position is still the old song's:
            // the new song has only just begun.
            self.anchor_ms = 0;
            self.anchor_at = now_ms;
        } else if toggled {
            // Paused or resumed without a word about the position: stop, or
            // carry on, from where the clock had got to.
            self.anchor_ms = self.position(now_ms);
            self.anchor_at = now_ms;
        }

        self.song = Some(song);
        self.report = Some(report);
        self.playing = session.playing;
        self.duration_ms = track.and_then(|t| t.duration_ms);
        new_song || new_report || toggled
    }

    /// Where the song is at `now_ms`, in milliseconds from its start.
    pub fn position(&self, now_ms: u64) -> u64 {
        let run = if self.playing { now_ms.saturating_sub(self.anchor_at) } else { 0 };
        let position = self.anchor_ms + run;
        self.duration_ms.map_or(position, |end| position.min(end))
    }

    pub fn playing(&self) -> bool {
        self.playing
    }
}
