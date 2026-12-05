//! The sleep timer: pausing the music after a while, or at the end of the song.

use app_core::sleep::{SleepChoice, SleepTimer, CHOICES, MORE_MS};

const MINUTE: u64 = 60_000;

#[test]
fn off_is_never_due() {
    let mut timer = SleepTimer::default();
    assert_eq!(timer.choice(), SleepChoice::Off);
    assert!(!timer.due(10 * 60 * MINUTE, Some("song")));
}

#[test]
fn minutes_are_due_once_their_time_has_come_and_then_it_is_off() {
    let mut timer = SleepTimer::default();
    timer.set(SleepChoice::Minutes(30), 1_000, Some("song"));
    assert_eq!(timer.choice(), SleepChoice::Minutes(30));
    assert_eq!(timer.left_ms(1_000), Some(30 * MINUTE));
    assert!(!timer.due(1_000 + 29 * MINUTE, Some("another song")));
    assert!(timer.due(1_000 + 30 * MINUTE, Some("song")));
    assert_eq!(timer.choice(), SleepChoice::Off);
    assert!(!timer.due(1_000 + 31 * MINUTE, Some("song")));
}

#[test]
fn the_end_of_the_song_is_when_another_song_starts() {
    let mut timer = SleepTimer::default();
    timer.set(SleepChoice::EndOfSong, 0, Some("one"));
    assert!(!timer.due(MINUTE, Some("one")));
    // Paused, or between songs: not yet.
    assert!(!timer.due(2 * MINUTE, None));
    assert!(timer.due(3 * MINUTE, Some("two")));
    assert_eq!(timer.choice(), SleepChoice::Off);
}

#[test]
fn a_song_played_again_from_its_end_has_ended() {
    // Repeat one: the same song, from its last seconds back to its start.
    let mut timer = SleepTimer::default();
    timer.set(SleepChoice::EndOfSong, 0, Some("one"));
    let length = Some(3 * MINUTE);
    timer.heard(0, 60_000, length, true);
    assert!(!timer.due(0, Some("one")));
    // Two minutes on it is in its last seconds, then the player says it is at the start.
    timer.heard(2 * MINUTE - 2_000, 1_000, length, true);
    assert!(timer.due(2 * MINUTE, Some("one")));
    assert_eq!(timer.choice(), SleepChoice::Off);
}

#[test]
fn going_back_to_the_start_partway_is_not_the_end() {
    let mut timer = SleepTimer::default();
    timer.set(SleepChoice::EndOfSong, 0, Some("one"));
    let length = Some(4 * MINUTE);
    timer.heard(0, 30_000, length, true);
    // A minute in, the song is started again: it had not ended.
    timer.heard(MINUTE, 0, length, true);
    assert!(!timer.due(MINUTE, Some("one")));
    // Paused for a long while does not count as playing on to the end.
    timer.heard(2 * MINUTE, 2 * MINUTE, length, false);
    timer.heard(60 * MINUTE, 1_000, length, true);
    assert!(!timer.due(60 * MINUTE, Some("one")));
    // Nor does any of it while the timer waits for minutes.
    let mut minutes = SleepTimer::default();
    minutes.set(SleepChoice::Minutes(30), 0, Some("one"));
    minutes.heard(0, 3 * MINUTE + 50_000, length, true);
    minutes.heard(20_000, 0, length, true);
    assert!(!minutes.due(MINUTE, Some("one")));
}

#[test]
fn the_end_of_no_song_is_the_end_of_the_next_one() {
    let mut timer = SleepTimer::default();
    timer.set(SleepChoice::EndOfSong, 0, None);
    assert!(!timer.due(MINUTE, Some("one")));
    assert!(timer.due(5 * MINUTE, Some("two")));
}

#[test]
fn choosing_again_starts_again_and_off_stops_it() {
    let mut timer = SleepTimer::default();
    timer.set(SleepChoice::Minutes(15), 0, None);
    timer.set(SleepChoice::Minutes(15), 10 * MINUTE, None);
    assert!(!timer.due(15 * MINUTE, None));
    assert!(timer.due(25 * MINUTE, None));
    timer.set(SleepChoice::Minutes(60), 0, None);
    timer.set(SleepChoice::Off, 0, None);
    assert!(!timer.due(2 * 60 * MINUTE, None));
    assert_eq!(timer.left_ms(0), None);
}

#[test]
fn the_choices_offered() {
    assert_eq!(
        CHOICES,
        [
            SleepChoice::Off,
            SleepChoice::Minutes(15),
            SleepChoice::Minutes(30),
            SleepChoice::Minutes(45),
            SleepChoice::Minutes(60),
            SleepChoice::Minutes(90),
            SleepChoice::Minutes(120),
            SleepChoice::EndOfSong
        ]
    );
    assert_eq!(SleepChoice::Minutes(60).label(), "1 hour");
    assert_eq!(SleepChoice::Minutes(120).label(), "2 hours");
    assert_eq!(SleepChoice::Minutes(90).label(), "1 hour 30 minutes");
    assert_eq!(SleepChoice::Minutes(15).label(), "15 minutes");
    assert_eq!(SleepChoice::EndOfSong.label(), "At the end of this song");
    assert_eq!(SleepChoice::Off.label(), "Off");
}

#[test]
fn more_minutes_push_the_pause_back() {
    let mut timer = SleepTimer::default();
    timer.set(SleepChoice::Minutes(15), 0, None);
    assert!(timer.extend(MORE_MS, 10 * MINUTE));
    assert_eq!(timer.left_ms(10 * MINUTE), Some(20 * MINUTE));
    assert!(!timer.due(29 * MINUTE, None));
    assert!(timer.due(30 * MINUTE, None));
    // Only minutes running can have more.
    assert!(!timer.extend(MORE_MS, 0));
    timer.set(SleepChoice::EndOfSong, 0, Some("one"));
    assert!(!timer.extend(MORE_MS, 0));
}

#[test]
fn the_tooltip_says_only_a_timer_that_is_set() {
    assert_eq!(SleepChoice::Off.tooltip_line(), None);
    assert_eq!(SleepChoice::Minutes(30).tooltip_line(), Some("Sleep timer on"));
    assert_eq!(SleepChoice::EndOfSong.tooltip_line(), Some("Pausing after this song"));
}
