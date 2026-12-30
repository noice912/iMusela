//! Battery, Low Power Mode and full screen on a Mac.

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use super::{PowerFacts, PowerSource};
use crate::mac::{self, Notice, Screen, Window};

/// The slide from one Space to the next takes about this long; the windows
/// are looked at once more when it is over.
const SLIDE: Duration = Duration::from_millis(900);
/// The layer of the menu bar's own window.
const MENU_BAR: i32 = 24;
/// The most a camera housing takes from the top of a screen, in points.
const MOST_HOUSING: f64 = 40.0;

pub struct MacPowerSource;

impl MacPowerSource {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        MacPowerSource
    }
}

impl PowerSource for MacPowerSource {
    fn facts(&self) -> PowerFacts {
        PowerFacts {
            on_battery: mac::on_battery(),
            energy_saver: mac::low_power(),
            fullscreen: covered(&mac::screens(), &mac::windows(), std::process::id() as i32),
        }
    }

    fn subscribe(&self, tx: Sender<PowerFacts>) {
        let (notices, heard) = mpsc::channel();
        mac::watch(notices);
        std::thread::spawn(move || {
            let mut told = MacPowerSource.facts();
            if tx.send(told.clone()).is_err() {
                return;
            }
            let mut again = false;
            loop {
                let notice = if again {
                    match heard.recv_timeout(SLIDE) {
                        Ok(notice) => Some(notice),
                        Err(RecvTimeoutError::Timeout) => None,
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                } else {
                    match heard.recv() {
                        Ok(notice) => Some(notice),
                        Err(_) => return,
                    }
                };
                again = match notice {
                    Some(Notice::Front | Notice::Woke) => true,
                    Some(Notice::Power) => again,
                    Some(_) => continue,
                    None => false,
                };
                let now = MacPowerSource.facts();
                if now != told {
                    if tx.send(now.clone()).is_err() {
                        return;
                    }
                    told = now;
                }
            }
        });
    }
}

/// The displays that something fills the way a game or a video does. A window
/// that is only made as large as it goes leaves the menu bar showing. Beside a
/// camera housing a full-screen app starts below it, so there the missing menu
/// bar decides. `own` is this app's process: its own windows do not count.
pub fn covered(screens: &[Screen], windows: &[Window], own: i32) -> Vec<String> {
    let mut ids: Vec<String> = screens
        .iter()
        .filter(|screen| {
            let bar = windows.iter().any(|w| w.layer == MENU_BAR && w.height < 60.0 && w.width >= screen.width && over(w, screen));
            windows.iter().any(|w| {
                let from_top = w.y - screen.y;
                w.layer == 0
                    && w.pid != own
                    && (w.x - screen.x).abs() < 1.0
                    && (w.width - screen.width).abs() < 1.0
                    && (w.y + w.height - screen.y - screen.height).abs() < 1.0
                    && (from_top.abs() < 1.0 || (from_top > 0.0 && from_top <= MOST_HOUSING && !bar))
            })
        })
        .map(|screen| screen.id.clone())
        .collect();
    ids.sort();
    ids
}

fn over(window: &Window, screen: &Screen) -> bool {
    window.x < screen.x + screen.width
        && screen.x < window.x + window.width
        && window.y < screen.y + screen.height
        && screen.y < window.y + window.height
}
