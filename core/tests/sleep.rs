//! The sleep timer: pausing the music after a while, or at the end of the song.

use app_core::sleep::{SleepChoice, SleepTimer, CHOICES};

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
            SleepChoice::Minutes(120),
            SleepChoice::EndOfSong
        ]
    );
    assert_eq!(SleepChoice::Minutes(60).label(), "1 hour");
    assert_eq!(SleepChoice::Minutes(120).label(), "2 hours");
    assert_eq!(SleepChoice::Minutes(15).label(), "15 minutes");
    assert_eq!(SleepChoice::EndOfSong.label(), "At the end of this song");
    assert_eq!(SleepChoice::Off.label(), "Off");
}
