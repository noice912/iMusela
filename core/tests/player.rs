use app_core::displays::Display;
use app_core::player::{place, Shape};

/// A 1920 x 1080 display with a 48 pixel taskbar at the bottom.
fn free(scale: f64) -> Display {
    Display { id: "A".into(), x: 0, y: 0, width: 1920, height: 1032, scale }
}

fn bottom(area: &Display) -> i32 {
    area.y + area.height as i32
}

fn middle(area: &Display) -> i32 {
    area.x + area.width as i32 / 2
}

#[test]
fn every_shape_sits_at_the_bottom_middle_above_the_taskbar() {
    let free = free(1.0);
    for shape in [Shape::Handle, Shape::Bar, Shape::Card] {
        let at = place(shape, &free);
        assert_eq!(at.id, "A");
        assert!((middle(&at) - middle(&free)).abs() <= 1, "{shape:?} is off centre");
        assert!(bottom(&at) <= bottom(&free), "{shape:?} is over the taskbar");
        assert!(bottom(&free) - bottom(&at) <= 24, "{shape:?} floats too high");
        assert!(at.x >= free.x && at.y >= free.y, "{shape:?} leaves the display");
    }
}

#[test]
fn the_handle_is_small_the_bar_is_low_and_the_card_is_tall() {
    let free = free(1.0);
    let (handle, bar, card) =
        (place(Shape::Handle, &free), place(Shape::Bar, &free), place(Shape::Card, &free));
    assert!(handle.width <= 200 && handle.height <= 16, "{handle:?}");
    assert!(bar.height >= 56 && bar.height <= 80, "{bar:?}");
    assert!(card.height >= bar.height + 200, "{card:?}");
    assert_eq!(card.width, bar.width);
    // Growing from bar to card goes up; the bottom edge stays where it is.
    assert_eq!(bottom(&card), bottom(&bar));
}

#[test]
fn the_shapes_grow_with_the_displays_scaling() {
    let (once, twice) = (place(Shape::Bar, &free(1.0)), place(Shape::Bar, &free(2.0)));
    assert_eq!(twice.width, once.width * 2);
    assert_eq!(twice.height, once.height * 2);
    assert_eq!(twice.scale, 2.0);
}

#[test]
fn a_narrow_display_gets_a_narrower_player() {
    let narrow = Display { id: "N".into(), x: 100, y: 50, width: 500, height: 800, scale: 1.0 };
    for shape in [Shape::Bar, Shape::Card] {
        let at = place(shape, &narrow);
        assert!(at.width < 500, "{at:?}");
        assert!(at.x > 100 && at.x + (at.width as i32) < 600, "{at:?}");
        assert!(bottom(&at) <= 850 && at.y >= 50, "{at:?}");
    }
}

#[test]
fn a_short_display_gets_a_shorter_card() {
    let short = Display { id: "S".into(), x: 0, y: 0, width: 1920, height: 300, scale: 1.0 };
    let card = place(Shape::Card, &short);
    assert!(card.y >= 0 && card.height < 300, "{card:?}");
}

#[test]
fn the_player_follows_a_display_that_is_not_at_the_origin() {
    let left = Display { id: "L".into(), x: -2560, y: 200, width: 2560, height: 1400, scale: 1.25 };
    let bar = place(Shape::Bar, &left);
    assert!((middle(&bar) - (-1280)).abs() <= 1);
    assert!(bottom(&bar) <= 1600 && bottom(&bar) > 1500);
}
