//! Easy on the computer: calm on battery or in Energy Saver, out of the way of
//! anything full screen, and what the icon by the clock does meanwhile.

use app_core::displays::Display;
use app_core::power::{icon_mode, is_calm, quality, showing, IconMode, PowerFacts, Quality};
use app_core::settings::{CalmMode, Settings};

fn plugged_in() -> PowerFacts {
    PowerFacts::default()
}

fn on_battery() -> PowerFacts {
    PowerFacts { on_battery: true, ..PowerFacts::default() }
}

fn fullscreen_on(ids: &[&str]) -> PowerFacts {
    PowerFacts { fullscreen: ids.iter().map(|id| id.to_string()).collect(), ..PowerFacts::default() }
}

fn display(id: &str) -> Display {
    Display { id: id.into(), x: 0, y: 0, width: 1920, height: 1080, scale: 1.0 }
}

fn calm(mode: CalmMode) -> Settings {
    Settings { calm: mode, ..Settings::default() }
}

#[test]
fn a_machine_that_reports_nothing_counts_as_plugged_in_with_nothing_full_screen() {
    let facts = PowerFacts::default();
    assert!(!facts.on_battery);
    assert!(!facts.energy_saver);
    assert!(facts.fullscreen.is_empty());
}

#[test]
fn plugged_in_with_nothing_full_screen_is_full_quality() {
    assert_eq!(quality(&plugged_in(), &Settings::default(), "A"), Quality::Full);
    assert!(!is_calm(&plugged_in(), &Settings::default()));
}

#[test]
fn on_battery_is_calm() {
    assert_eq!(quality(&on_battery(), &Settings::default(), "A"), Quality::Calm);
    assert!(is_calm(&on_battery(), &Settings::default()));
}

#[test]
fn energy_saver_is_calm_even_when_plugged_in() {
    let facts = PowerFacts { energy_saver: true, ..PowerFacts::default() };
    assert_eq!(quality(&facts, &Settings::default(), "A"), Quality::Calm);
    assert!(is_calm(&facts, &Settings::default()));
}

#[test]
fn always_calm_is_calm_when_plugged_in() {
    assert_eq!(quality(&plugged_in(), &calm(CalmMode::Always), "A"), Quality::Calm);
    assert!(is_calm(&plugged_in(), &calm(CalmMode::Always)));
}

#[test]
fn never_calm_is_full_on_battery_and_in_energy_saver() {
    let facts = PowerFacts { on_battery: true, energy_saver: true, ..PowerFacts::default() };
    assert_eq!(quality(&facts, &calm(CalmMode::Never), "A"), Quality::Full);
    assert!(!is_calm(&facts, &calm(CalmMode::Never)));
}

#[test]
fn full_screen_hides_the_light_on_that_display_only() {
    let facts = fullscreen_on(&["A"]);
    assert_eq!(quality(&facts, &Settings::default(), "A"), Quality::Hidden);
    assert_eq!(quality(&facts, &Settings::default(), "B"), Quality::Full);
}

#[test]
fn full_screen_does_not_hide_when_stepping_aside_is_switched_off() {
    let settings = Settings { hide_for_fullscreen: false, ..Settings::default() };
    assert_eq!(quality(&fullscreen_on(&["A"]), &settings, "A"), Quality::Full);
}

#[test]
fn hidden_wins_over_calm() {
    let facts = PowerFacts { on_battery: true, fullscreen: vec!["A".into()], ..PowerFacts::default() };
    assert_eq!(quality(&facts, &Settings::default(), "A"), Quality::Hidden);
    assert_eq!(quality(&facts, &Settings::default(), "B"), Quality::Calm);
}

#[test]
fn showing_drops_only_the_hidden_displays_and_keeps_the_order() {
    let displays = [display("A"), display("B"), display("C")];
    let shown = showing(&displays, &fullscreen_on(&["B"]), &Settings::default());
    assert_eq!(shown, vec![display("A"), display("C")]);
    assert_eq!(showing(&displays, &plugged_in(), &Settings::default()), displays.to_vec());
    assert_eq!(showing(&displays, &on_battery(), &Settings::default()), displays.to_vec());
}

// The icon by the clock: (facts, settings, active, playing, primary display).

#[test]
fn the_icon_beats_while_a_song_plays_at_full_quality() {
    let mode = icon_mode(&plugged_in(), &Settings::default(), true, true, Some("A"));
    assert_eq!(mode, IconMode::Beating);
}

#[test]
fn the_icon_is_the_apps_own_when_nothing_has_played_lately() {
    let mode = icon_mode(&plugged_in(), &Settings::default(), false, false, Some("A"));
    assert_eq!(mode, IconMode::App);
}

#[test]
fn the_icon_is_the_apps_own_when_the_cover_icon_is_switched_off() {
    let settings = Settings { icon_on: false, ..Settings::default() };
    assert_eq!(icon_mode(&plugged_in(), &settings, true, true, Some("A")), IconMode::App);
}

#[test]
fn the_icon_keeps_the_cover_but_stops_beating_through_a_short_pause() {
    let mode = icon_mode(&plugged_in(), &Settings::default(), true, false, Some("A"));
    assert_eq!(mode, IconMode::Still);
}

#[test]
fn the_icon_stops_beating_in_calm() {
    assert_eq!(icon_mode(&on_battery(), &Settings::default(), true, true, Some("A")), IconMode::Still);
    assert_eq!(
        icon_mode(&plugged_in(), &calm(CalmMode::Always), true, true, Some("A")),
        IconMode::Still
    );
}

#[test]
fn the_icon_stops_beating_when_the_taskbars_display_has_something_full_screen() {
    let facts = fullscreen_on(&["A"]);
    assert_eq!(icon_mode(&facts, &Settings::default(), true, true, Some("A")), IconMode::Still);
    // Full screen somewhere else does not matter to the icon.
    assert_eq!(icon_mode(&facts, &Settings::default(), true, true, Some("B")), IconMode::Beating);
    // Nor does it when no primary display is known.
    assert_eq!(icon_mode(&facts, &Settings::default(), true, true, None), IconMode::Beating);
}

#[test]
fn the_icon_beats_even_with_the_light_switched_off() {
    let settings = Settings { light_on: false, ..Settings::default() };
    assert_eq!(icon_mode(&plugged_in(), &settings, true, true, Some("A")), IconMode::Beating);
}
