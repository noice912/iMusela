use app_core::displays::{stage_display, Display};
use app_core::settings::Settings;

fn display(id: &str, x: i32) -> Display {
    Display { id: id.to_string(), x, y: 0, width: 1920, height: 1080, scale: 1.0 }
}

#[test]
fn the_big_screen_fills_the_second_monitor_by_itself() {
    let displays = [display("MAIN", 0), display("SIDE", 1920)];
    let chosen = stage_display(&displays, &Settings::default(), Some("MAIN"));
    assert_eq!(chosen.map(|d| d.id), Some("SIDE".to_string()));
}

#[test]
fn the_second_monitor_is_whichever_is_not_the_main_one() {
    let displays = [display("SIDE", -1920), display("MAIN", 0)];
    let chosen = stage_display(&displays, &Settings::default(), Some("MAIN"));
    assert_eq!(chosen.map(|d| d.id), Some("SIDE".to_string()));
}

#[test]
fn with_one_monitor_it_never_covers_it_unless_asked() {
    let displays = [display("MAIN", 0)];
    assert_eq!(stage_display(&displays, &Settings::default(), Some("MAIN")), None);
    let asked = Settings { stage_here: true, ..Settings::default() };
    assert_eq!(stage_display(&displays, &asked, Some("MAIN")).map(|d| d.id), Some("MAIN".to_string()));
}

#[test]
fn switched_off_it_is_nowhere() {
    let displays = [display("MAIN", 0), display("SIDE", 1920)];
    let off = Settings { stage_on: false, stage_here: true, ..Settings::default() };
    assert_eq!(stage_display(&displays, &off, Some("MAIN")), None);
}

#[test]
fn with_no_monitors_or_no_main_known_it_picks_sensibly() {
    assert_eq!(stage_display(&[], &Settings::default(), Some("MAIN")), None);
    // Not knowing the main one, the first is taken as main.
    let displays = [display("A", 0), display("B", 1920)];
    assert_eq!(stage_display(&displays, &Settings::default(), None).map(|d| d.id), Some("B".to_string()));
}
