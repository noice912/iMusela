//! Reading time-stamped lyrics.

use app_core::lyrics::lrc::{parse, MAX_LINES, MAX_LINE_CHARS};
use app_core::lyrics::Line;

fn line(at_ms: u64, text: &str) -> Line {
    Line { at_ms, text: text.into() }
}

#[test]
fn reads_minutes_seconds_and_hundredths() {
    assert_eq!(parse("[00:12.34]First line\n[01:02.50]Second line"), vec![
        line(12_340, "First line"),
        line(62_500, "Second line"),
    ]);
}

#[test]
fn reads_thousandths_tenths_and_whole_seconds() {
    assert_eq!(parse("[00:01.234]a\n[00:02.5]b\n[00:03]c\n[12:00.00]d"), vec![
        line(1_234, "a"),
        line(2_500, "b"),
        line(3_000, "c"),
        line(720_000, "d"),
    ]);
}

#[test]
fn reads_hundredths_after_a_colon_as_some_lyrics_write_them() {
    assert_eq!(parse("[00:12:34]First line\n[01:02:50]Second <01:03:00>line"), vec![
        line(12_340, "First line"),
        line(62_500, "Second line"),
    ]);
}

#[test]
fn a_line_with_several_times_appears_at_each() {
    assert_eq!(parse("[00:10.00][00:30.00]Chorus\n[00:20.00]Verse"), vec![
        line(10_000, "Chorus"),
        line(20_000, "Verse"),
        line(30_000, "Chorus"),
    ]);
}

#[test]
fn lines_come_back_in_time_order() {
    assert_eq!(parse("[00:30.00]late\n[00:10.00]early"), vec![line(10_000, "early"), line(30_000, "late")]);
}

#[test]
fn information_tags_are_not_lyrics() {
    let text = "[ar:Somebody]\n[ti:Something]\n[al:An Album]\n[length:03:20]\n[by:someone]\n[00:05.00]Words";
    assert_eq!(parse(text), vec![line(5_000, "Words")]);
}

#[test]
fn an_offset_tag_moves_every_line() {
    // A positive offset means the lyrics come that much sooner.
    assert_eq!(parse("[offset:+500]\n[00:10.00]a"), vec![line(9_500, "a")]);
    assert_eq!(parse("[offset:-250]\n[00:10.00]a"), vec![line(10_250, "a")]);
    // Never before the start of the song.
    assert_eq!(parse("[offset:5000]\n[00:01.00]a"), vec![line(0, "a")]);
    // However the tag is written.
    assert_eq!(parse("[Offset:+500]\n[00:10.00]a"), vec![line(9_500, "a")]);
    assert_eq!(parse("[OFFSET: 500]\n[00:10.00]a"), vec![line(9_500, "a")]);
}

#[test]
fn an_empty_line_is_kept_as_a_pause() {
    assert_eq!(parse("[00:10.00]Words\n[00:15.00]\n[00:30.00]More"), vec![
        line(10_000, "Words"),
        line(15_000, ""),
        line(30_000, "More"),
    ]);
}

#[test]
fn spaces_around_the_words_are_dropped() {
    assert_eq!(parse("[00:10.00]   Words here  \r\n[00:11.00]\tMore"), vec![
        line(10_000, "Words here"),
        line(11_000, "More"),
    ]);
}

#[test]
fn word_by_word_times_inside_a_line_are_removed() {
    assert_eq!(parse("[00:10.00]<00:10.00>One <00:10.50>two <00:11.00>three"), vec![line(10_000, "One two three")]);
}

#[test]
fn square_brackets_inside_the_words_stay() {
    assert_eq!(parse("[00:10.00]Hello [whispered] there"), vec![line(10_000, "Hello [whispered] there")]);
}

#[test]
fn lines_without_a_time_are_left_out() {
    assert_eq!(parse("Just some words\n[00:10.00]Timed\nMore words"), vec![line(10_000, "Timed")]);
}

#[test]
fn a_byte_order_mark_before_the_first_line_does_not_lose_it() {
    // Text saved by Notepad and some lyrics tools starts with one.
    assert_eq!(parse("\u{FEFF}[00:01.00]First\n[00:02.00]Second"), vec![
        line(1_000, "First"),
        line(2_000, "Second"),
    ]);
    assert_eq!(parse("\u{FEFF}[offset:+500]\n[00:10.00]a"), vec![line(9_500, "a")]);
}

#[test]
fn rubbish_gives_nothing() {
    assert!(parse("").is_empty());
    assert!(parse("no lyrics here").is_empty());
    assert!(parse("[xx:yy.zz]bad\n[1:2:3]bad\n[00:99.00]bad seconds\n[]").is_empty());
}

// Lyrics come from the internet, so a hostile or broken answer must not be
// able to take much memory.

#[test]
fn a_very_long_line_is_cut_short() {
    let text = format!("[00:10.00]{}", "la ".repeat(5_000));
    let lines = parse(&text);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].text.chars().count(), MAX_LINE_CHARS);
}

#[test]
fn no_more_than_the_most_lines_come_back() {
    let text: String = (0..MAX_LINES + 500).map(|i| format!("[{:02}:{:02}.00]line
", i / 60, i % 60)).collect();
    assert_eq!(parse(&text).len(), MAX_LINES);
}

#[test]
fn many_times_on_one_long_line_cannot_multiply_past_the_limit() {
    let times = "[00:01.00]".repeat(50_000);
    let text = format!("{times}{}", "x".repeat(10_000));
    let lines = parse(&text);
    assert_eq!(lines.len(), MAX_LINES);
    assert!(lines.iter().all(|line| line.text.chars().count() <= MAX_LINE_CHARS));
}
