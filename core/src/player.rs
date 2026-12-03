//! Where the desktop player sits. Pure: it decides, something else moves the window.

use crate::displays::Display;

/// How much of the player is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A slim tab above the taskbar: the player at rest.
    Handle,
    /// The buttons, the song and the seek line.
    Bar,
    /// The bar with the cover flow or the settings above it.
    Card,
}

/// How much taller the card is than the bar: room for the cover flow.
const CARD_ABOVE_BAR: f64 = 276.0;
/// The least room kept between the player and the sides of the display.
const SIDE_MARGIN: f64 = 16.0;

/// Where the player goes in `free`, the part of a display that the taskbar
/// leaves free: at the bottom, in the middle.
pub fn place(shape: Shape, free: &Display) -> Display {
    // Sizes as the eye sees them; the display's scaling turns them into pixels.
    let (width, height, gap) = match shape {
        Shape::Handle => (140.0, 8.0, 4.0),
        Shape::Bar => (720.0, 64.0, 12.0),
        Shape::Card => (720.0, 64.0 + CARD_ABOVE_BAR, 12.0),
    };
    let scaled = |size: f64| (size * free.scale).round() as u32;
    let margin = scaled(SIDE_MARGIN);
    let gap = scaled(gap).min(free.height / 4);
    // Never wider or taller than the display leaves room for.
    let width = scaled(width).min(free.width.saturating_sub(2 * margin));
    let height = scaled(height).min(free.height.saturating_sub(gap + margin));
    Display {
        id: free.id.clone(),
        x: free.x + (free.width.saturating_sub(width) / 2) as i32,
        y: free.y + (free.height - gap - height) as i32,
        width,
        height,
        scale: free.scale,
    }
}
