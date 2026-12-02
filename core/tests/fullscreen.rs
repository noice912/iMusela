//! Which displays have something full screen in front. The system only says
//! "a full-screen window opened" or "one closed"; this keeps track of where.

use app_core::power::fullscreen::{Front, Tracker};

fn front(display: &str, window: isize, covers: bool) -> Front {
    Front { display: display.into(), window, covers }
}

/// Every window that was noted is still there and still covers its display.
fn all_there(_: &str, _: isize) -> bool {
    true
}

#[test]
fn nothing_is_full_screen_at_first() {
    assert!(Tracker::new().displays().is_empty());
}

#[test]
fn a_covering_window_in_front_when_one_opens_marks_its_display() {
    let mut tracker = Tracker::new();
    assert_eq!(tracker.notice(true, Some(&front("A", 1, true)), all_there), vec!["A"]);
    assert_eq!(tracker.displays(), vec!["A"]);
}

#[test]
fn a_window_that_does_not_cover_its_display_marks_nothing() {
    let mut tracker = Tracker::new();
    assert!(tracker.notice(true, Some(&front("A", 1, false)), all_there).is_empty());
}

#[test]
fn nothing_in_front_marks_nothing() {
    let mut tracker = Tracker::new();
    assert!(tracker.notice(true, None, all_there).is_empty());
}

#[test]
fn a_window_that_is_gone_frees_its_display_whatever_the_notice_says() {
    let mut tracker = Tracker::new();
    tracker.notice(true, Some(&front("A", 1, true)), all_there);
    let gone = |_: &str, window: isize| window != 1;
    assert!(tracker.clone().notice(false, None, gone).is_empty());
    assert!(tracker.notice(true, Some(&front("B", 2, false)), gone).is_empty());
}

#[test]
fn switching_to_an_ordinary_window_on_the_same_display_frees_it() {
    let mut tracker = Tracker::new();
    tracker.notice(true, Some(&front("A", 1, true)), all_there);
    assert!(tracker.notice(false, Some(&front("A", 2, false)), all_there).is_empty());
}

#[test]
fn working_on_another_display_leaves_the_full_screen_one_marked() {
    let mut tracker = Tracker::new();
    tracker.notice(true, Some(&front("A", 1, true)), all_there);
    assert_eq!(tracker.notice(false, Some(&front("B", 2, false)), all_there), vec!["A"]);
    assert_eq!(tracker.notice(true, Some(&front("B", 2, false)), all_there), vec!["A"]);
}

#[test]
fn a_close_somewhere_else_does_not_free_the_display_whose_window_is_still_in_front() {
    let mut tracker = Tracker::new();
    tracker.notice(true, Some(&front("A", 1, true)), all_there);
    assert_eq!(tracker.notice(false, Some(&front("A", 1, true)), all_there), vec!["A"]);
}

#[test]
fn a_window_that_left_full_screen_frees_its_display_even_if_it_still_fills_it() {
    // A window that goes from full screen back to filling the screen the
    // ordinary way: same window, in front, and the system says "closed".
    let mut tracker = Tracker::new();
    tracker.notice(true, Some(&front("A", 1, true)), all_there);
    assert!(tracker.notice(false, Some(&front("A", 1, false)), all_there).is_empty());
}

#[test]
fn a_closed_notice_never_marks_a_display() {
    let mut tracker = Tracker::new();
    assert!(tracker.notice(false, Some(&front("A", 1, true)), all_there).is_empty());
}

#[test]
fn two_displays_can_be_full_screen_at_once_and_come_back_in_order() {
    let mut tracker = Tracker::new();
    tracker.notice(true, Some(&front("B", 2, true)), all_there);
    assert_eq!(tracker.notice(true, Some(&front("A", 1, true)), all_there), vec!["A", "B"]);
}

#[test]
fn a_second_full_screen_window_on_the_same_display_replaces_the_first() {
    let mut tracker = Tracker::new();
    tracker.notice(true, Some(&front("A", 1, true)), all_there);
    tracker.notice(true, Some(&front("A", 2, true)), all_there);
    assert_eq!(tracker.displays(), vec!["A"]);
    // The first window going away no longer matters.
    let first_gone = |_: &str, window: isize| window != 1;
    assert_eq!(tracker.notice(false, None, first_gone), vec!["A"]);
}
