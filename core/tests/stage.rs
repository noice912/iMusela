use app_core::displays::{stage_display, Display};
use app_core::settings::Settings;

fn display(id: &str, x: i32) -> Display {
    Display { id: id.to_string(), x, y: 0, width: 1920, height: 1080, scale: 1.0 }
}

#[test]
fn the_big_screen_fills_the_second_monitor_by_itself() {
    let displays = [display("MAIN", 0), display("SIDE", 1920)];
    let chosen = stage_display(&displays, &Settings::default(), Some("MAIN"), None);
    assert_eq!(chosen.map(|d| d.id), Some("SIDE".to_string()));
}

#[test]
fn the_second_monitor_is_whichever_is_not_the_main_one() {
    let displays = [display("SIDE", -1920), display("MAIN", 0)];
    let chosen = stage_display(&displays, &Settings::default(), Some("MAIN"), None);
    assert_eq!(chosen.map(|d| d.id), Some("SIDE".to_string()));
}

#[test]
fn with_one_monitor_it_never_covers_it_unless_asked() {
    let displays = [display("MAIN", 0)];
    assert_eq!(stage_display(&displays, &Settings::default(), Some("MAIN"), None), None);
    let asked = Settings { stage_here: true, ..Settings::default() };
    assert_eq!(stage_display(&displays, &asked, Some("MAIN"), None).map(|d| d.id), Some("MAIN".to_string()));
}

#[test]
fn switched_off_it_is_nowhere() {
    let displays = [display("MAIN", 0), display("SIDE", 1920)];
    let off = Settings { stage_on: false, stage_here: true, ..Settings::default() };
    assert_eq!(stage_display(&displays, &off, Some("MAIN"), None), None);
}

#[test]
fn with_no_monitors_or_no_main_known_it_picks_sensibly() {
    assert_eq!(stage_display(&[], &Settings::default(), Some("MAIN"), None), None);
    // Not knowing the main one, the first is taken as main.
    let displays = [display("A", 0), display("B", 1920)];
    assert_eq!(stage_display(&displays, &Settings::default(), None, None).map(|d| d.id), Some("B".to_string()));
}

#[test]
fn cast_to_a_tv_it_goes_there_even_when_switched_off() {
    let displays = [display("MAIN", 0), display("SIDE", 1920), display("TV", 3840)];
    let chosen = stage_display(&displays, &Settings::default(), Some("MAIN"), Some("TV"));
    assert_eq!(chosen.map(|d| d.id), Some("TV".to_string()));
    let off = Settings { stage_on: false, ..Settings::default() };
    assert_eq!(stage_display(&displays, &off, Some("MAIN"), Some("TV")).map(|d| d.id), Some("TV".to_string()));
}

#[test]
fn a_tv_that_has_gone_is_not_cast_to() {
    let displays = [display("MAIN", 0), display("SIDE", 1920)];
    let chosen = stage_display(&displays, &Settings::default(), Some("MAIN"), Some("TV"));
    assert_eq!(chosen.map(|d| d.id), Some("SIDE".to_string()));
}
use app_core::displays::{stage_window_display, stage_window_place};
use app_core::settings::WindowPlace;

#[test]
fn with_one_monitor_it_opens_in_a_window_by_itself() {
    let displays = [display("MAIN", 0)];
    let chosen = stage_window_display(&displays, &Settings::default(), Some("MAIN"), None);
    assert_eq!(chosen.map(|d| d.id), Some("MAIN".to_string()));
}

#[test]
fn asked_to_cover_the_only_monitor_it_does_that_and_opens_no_window() {
    let displays = [display("MAIN", 0)];
    let asked = Settings { stage_here: true, ..Settings::default() };
    assert_eq!(stage_window_display(&displays, &asked, Some("MAIN"), None), None);
    assert!(stage_display(&displays, &asked, Some("MAIN"), None).is_some());
}

#[test]
fn with_a_second_monitor_or_a_tv_there_is_no_window() {
    let two = [display("MAIN", 0), display("SIDE", 1920)];
    assert_eq!(stage_window_display(&two, &Settings::default(), Some("MAIN"), None), None);
    let tv = [display("MAIN", 0), display("TV", 1920)];
    assert_eq!(stage_window_display(&tv, &Settings::default(), Some("MAIN"), Some("TV")), None);
}

#[test]
fn switched_off_there_is_no_window() {
    let displays = [display("MAIN", 0)];
    let closed = Settings { stage_window: false, ..Settings::default() };
    assert_eq!(stage_window_display(&displays, &closed, Some("MAIN"), None), None);
    let off = Settings { stage_on: false, ..Settings::default() };
    assert_eq!(stage_window_display(&displays, &off, Some("MAIN"), None), None);
    assert_eq!(stage_window_display(&[], &Settings::default(), Some("MAIN"), None), None);
}

/// The part of a 1920 x 1080 laptop screen the taskbar leaves free.
fn work() -> Display {
    Display { id: "MAIN".into(), x: 0, y: 0, width: 1920, height: 1032, scale: 1.25 }
}

fn bounds(d: &Display) -> (i32, i32, u32, u32) {
    (d.x, d.y, d.width, d.height)
}

#[test]
fn a_new_window_takes_three_quarters_of_the_free_screen_in_the_middle() {
    assert_eq!(bounds(&stage_window_place(&work(), None)), (240, 129, 1440, 774));
}

#[test]
fn the_window_opens_where_it_was_left() {
    let left = WindowPlace { x: 100, y: 50, width: 1200, height: 800 };
    assert_eq!(bounds(&stage_window_place(&work(), Some(&left))), (100, 50, 1200, 800));
}

#[test]
fn a_window_left_off_the_screen_comes_back_in_the_middle() {
    let gone = WindowPlace { x: -12000, y: 0, width: 1200, height: 800 };
    assert_eq!(bounds(&stage_window_place(&work(), Some(&gone))), (240, 129, 1440, 774));
}

#[test]
fn a_window_bigger_than_the_screen_is_brought_inside_it() {
    let huge = WindowPlace { x: -100, y: 500, width: 3000, height: 2000 };
    assert_eq!(bounds(&stage_window_place(&work(), Some(&huge))), (0, 0, 1920, 1032));
}

#[test]
fn a_small_screen_still_gets_a_window_it_can_use() {
    // 1366 x 728 free at 100%: three quarters of its height would be under
    // the smallest the page is made for (900 x 560), so it takes that.
    let small = Display { id: "MAIN".into(), x: 0, y: 0, width: 1366, height: 728, scale: 1.0 };
    assert_eq!(bounds(&stage_window_place(&small, None)), (171, 84, 1024, 560));
}
