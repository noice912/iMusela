use app_core::displays::{any_light_wanted, reconcile, Display, WindowAction};
use app_core::settings::Settings;

fn display(id: &str, x: i32) -> Display {
    Display { id: id.to_string(), x, y: 0, width: 1920, height: 1080, scale: 1.0 }
}

fn off(ids: &[&str]) -> Settings {
    Settings { displays_off: ids.iter().map(|s| s.to_string()).collect(), ..Settings::default() }
}

#[test]
fn every_display_gets_a_light_when_active() {
    let displays = [display("A", 0), display("B", 1920)];
    let actions = reconcile(&displays, &[], &Settings::default(), true);
    assert_eq!(
        actions,
        vec![WindowAction::Open(displays[0].clone()), WindowAction::Open(displays[1].clone())]
    );
}

#[test]
fn not_active_closes_every_open_light() {
    let displays = [display("A", 0), display("B", 1920)];
    let actions = reconcile(&displays, &displays, &Settings::default(), false);
    assert_eq!(actions, vec![WindowAction::Close("A".into()), WindowAction::Close("B".into())]);
}

#[test]
fn not_active_opens_nothing() {
    let displays = [display("A", 0)];
    assert_eq!(reconcile(&displays, &[], &Settings::default(), false), vec![]);
}

#[test]
fn a_display_switched_off_gets_no_light() {
    let displays = [display("A", 0), display("B", 1920)];
    let actions = reconcile(&displays, &[], &off(&["B"]), true);
    assert_eq!(actions, vec![WindowAction::Open(displays[0].clone())]);
}

#[test]
fn switching_a_display_off_closes_its_open_light() {
    let displays = [display("A", 0), display("B", 1920)];
    let actions = reconcile(&displays, &displays, &off(&["B"]), true);
    assert_eq!(actions, vec![WindowAction::Close("B".into())]);
}

#[test]
fn a_display_that_disappears_has_its_light_closed() {
    let before = [display("A", 0), display("B", 1920)];
    let now = [display("A", 0)];
    let actions = reconcile(&now, &before, &Settings::default(), true);
    assert_eq!(actions, vec![WindowAction::Close("B".into())]);
}

#[test]
fn a_size_or_scaling_change_moves_the_light_instead_of_reopening_it() {
    let before = [display("A", 0)];
    let resized = Display { width: 2560, height: 1440, ..display("A", 0) };
    let rescaled = Display { scale: 1.5, ..display("A", 0) };
    let moved = display("A", -1920);
    for changed in [resized, rescaled, moved] {
        let actions = reconcile(&[changed.clone()], &before, &Settings::default(), true);
        assert_eq!(actions, vec![WindowAction::Move(changed)]);
    }
}

#[test]
fn nothing_to_do_when_everything_already_matches() {
    let displays = [display("A", 0), display("B", 1920)];
    assert_eq!(reconcile(&displays, &displays, &Settings::default(), true), vec![]);
}

#[test]
fn the_light_switched_off_closes_everything_even_while_playing() {
    let displays = [display("A", 0)];
    let settings = Settings { light_on: false, ..Settings::default() };
    assert_eq!(
        reconcile(&displays, &displays, &settings, true),
        vec![WindowAction::Close("A".into())]
    );
    assert_eq!(reconcile(&displays, &[], &settings, true), vec![]);
}

// Listening to the music is only worth it while some display shows a light.

#[test]
fn a_light_is_wanted_while_playing_with_a_display_switched_on() {
    let displays = [display("A", 0), display("B", 1920)];
    assert!(any_light_wanted(&displays, &Settings::default(), true));
    assert!(any_light_wanted(&displays, &off(&["A"]), true));
}

#[test]
fn no_light_is_wanted_when_every_display_is_switched_off() {
    let displays = [display("A", 0), display("B", 1920)];
    assert!(!any_light_wanted(&displays, &off(&["A", "B"]), true));
}

#[test]
fn no_light_is_wanted_when_the_light_is_switched_off() {
    let displays = [display("A", 0)];
    let settings = Settings { light_on: false, ..Settings::default() };
    assert!(!any_light_wanted(&displays, &settings, true));
}

#[test]
fn no_light_is_wanted_when_nothing_plays_or_nothing_is_connected() {
    assert!(!any_light_wanted(&[display("A", 0)], &Settings::default(), false));
    assert!(!any_light_wanted(&[], &Settings::default(), true));
}
