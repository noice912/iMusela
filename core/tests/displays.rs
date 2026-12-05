use app_core::displays::{
    any_light_wanted, lyrics_display, lyrics_region, player_display, reconcile,
    reconcile_wanted, Display,
    WindowAction,
};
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
        let actions = reconcile(std::slice::from_ref(&changed), &before, &Settings::default(), true);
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

#[test]
fn a_wanted_window_that_is_not_open_is_opened() {
    let a = display("A", 0);
    assert_eq!(reconcile_wanted(std::slice::from_ref(&a), &[]), vec![WindowAction::Open(a)]);
}

#[test]
fn an_open_window_that_is_not_wanted_is_closed() {
    let a = display("A", 0);
    assert_eq!(reconcile_wanted(&[], &[a]), vec![WindowAction::Close("A".into())]);
}

#[test]
fn a_window_whose_display_changed_is_moved_and_one_that_did_not_is_left() {
    let a = display("A", 0);
    let moved = Display { width: 2560, ..a.clone() };
    assert_eq!(reconcile_wanted(std::slice::from_ref(&moved), std::slice::from_ref(&a)), vec![WindowAction::Move(moved)]);
    let same = [a];
    assert_eq!(reconcile_wanted(&same, &same), vec![]);
}

#[test]
fn a_window_that_changes_display_closes_on_one_and_opens_on_the_other() {
    let a = display("A", 0);
    let b = display("B", 1920);
    assert_eq!(
        reconcile_wanted(std::slice::from_ref(&b), &[a]),
        vec![WindowAction::Open(b), WindowAction::Close("A".into())]
    );
}

fn lyrics_on(chosen: Option<&str>) -> Settings {
    Settings { lyrics_display: chosen.map(str::to_string), ..Settings::default() }
}

#[test]
fn lyrics_go_on_the_chosen_display() {
    let displays = [display("A", 0), display("B", 1920)];
    let on = lyrics_display(&displays, &lyrics_on(Some("B")), Some("A"), true, true);
    assert_eq!(on, Some(displays[1].clone()));
}

#[test]
fn lyrics_go_on_the_main_display_when_none_is_chosen() {
    let displays = [display("A", 0), display("B", 1920)];
    let on = lyrics_display(&displays, &lyrics_on(None), Some("B"), true, true);
    assert_eq!(on, Some(displays[1].clone()));
}

#[test]
fn lyrics_go_on_the_main_display_when_the_chosen_one_is_unplugged() {
    let displays = [display("A", 0), display("B", 1920)];
    let on = lyrics_display(&displays, &lyrics_on(Some("GONE")), Some("B"), true, true);
    assert_eq!(on, Some(displays[1].clone()));
}

#[test]
fn lyrics_go_on_the_first_display_when_the_main_one_is_unknown() {
    let displays = [display("A", 0), display("B", 1920)];
    assert_eq!(lyrics_display(&displays, &lyrics_on(None), None, true, true), Some(displays[0].clone()));
    assert_eq!(
        lyrics_display(&displays, &lyrics_on(None), Some("GONE"), true, true),
        Some(displays[0].clone())
    );
}

#[test]
fn no_lyrics_window_without_lyrics() {
    let displays = [display("A", 0)];
    assert_eq!(lyrics_display(&displays, &lyrics_on(None), Some("A"), false, true), None);
}

#[test]
fn no_lyrics_window_when_lyrics_are_switched_off() {
    let displays = [display("A", 0)];
    let off = Settings { lyrics_on: false, ..Settings::default() };
    assert_eq!(lyrics_display(&displays, &off, Some("A"), true, true), None);
}

#[test]
fn no_lyrics_window_when_nothing_plays() {
    let displays = [display("A", 0)];
    assert_eq!(lyrics_display(&displays, &lyrics_on(None), Some("A"), true, false), None);
}

#[test]
fn no_lyrics_window_without_a_display() {
    assert_eq!(lyrics_display(&[], &lyrics_on(None), None, true, true), None);
}

#[test]
fn the_light_being_off_does_not_take_the_lyrics_away() {
    let displays = [display("A", 0)];
    let settings = Settings { light_on: false, displays_off: vec!["A".into()], ..Settings::default() };
    assert_eq!(lyrics_display(&displays, &settings, Some("A"), true, true), Some(displays[0].clone()));
}

#[test]
fn the_lyrics_take_the_lower_right_of_the_free_part_of_the_display() {
    // A 1920 x 1080 display with a 48 pixel taskbar at the bottom.
    let free = Display { id: "A".into(), x: 0, y: 0, width: 1920, height: 1032, scale: 1.0 };
    let region = lyrics_region(&free);
    assert_eq!(region.id, "A");
    assert_eq!(region.scale, 1.0);
    // It ends exactly at the right and bottom edges of the free part.
    assert_eq!(region.x + region.width as i32, 1920);
    assert_eq!(region.y + region.height as i32, 1032);
    // It is a good part of the display, but far from all of it.
    assert!(region.width >= 1920 / 2 && region.width <= 1920 * 3 / 4, "{}", region.width);
    assert!(region.height >= 1032 / 3 && region.height <= 1032 * 2 / 3, "{}", region.height);
}

#[test]
fn the_lyrics_region_follows_a_display_that_is_not_at_the_origin() {
    let free = Display { id: "B".into(), x: -2560, y: 200, width: 2560, height: 1400, scale: 1.25 };
    let region = lyrics_region(&free);
    assert_eq!(region.x + region.width as i32, 0);
    assert_eq!(region.y + region.height as i32, 1600);
    assert!(region.x >= -2560 && region.y >= 200);
    assert_eq!(region.scale, 1.25);
}

fn player_on(chosen: Option<&str>) -> Settings {
    Settings { lyrics_display: chosen.map(str::to_string), ..Settings::default() }
}

#[test]
fn the_player_goes_where_the_lyrics_go() {
    let displays = [display("A", 0), display("B", 1920)];
    assert_eq!(
        player_display(&displays, &player_on(Some("B")), Some("A"), true, true),
        Some(displays[1].clone())
    );
    assert_eq!(
        player_display(&displays, &player_on(None), Some("B"), true, true),
        Some(displays[1].clone())
    );
    assert_eq!(
        player_display(&displays, &player_on(Some("GONE")), None, true, true),
        Some(displays[0].clone())
    );
}

#[test]
fn the_player_does_not_need_the_lyrics_or_the_light_to_be_on() {
    let displays = [display("A", 0)];
    let settings = Settings { lyrics_on: false, light_on: false, ..Settings::default() };
    assert_eq!(player_display(&displays, &settings, Some("A"), true, true), Some(displays[0].clone()));
}

#[test]
fn no_player_when_it_is_switched_off_when_nothing_plays_or_without_a_song() {
    let displays = [display("A", 0)];
    let off = Settings { player_on: false, ..Settings::default() };
    assert_eq!(player_display(&displays, &off, Some("A"), true, true), None);
    assert_eq!(player_display(&displays, &Settings::default(), Some("A"), true, false), None);
    assert_eq!(player_display(&displays, &Settings::default(), Some("A"), false, true), None);
    assert_eq!(player_display(&[], &Settings::default(), None, true, true), None);
}
