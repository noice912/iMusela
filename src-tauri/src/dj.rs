//! Spotify's DJ X button: while the DJ plays, Spotify shows its own round DJ
//! button beside the lyrics button, and the player shows one too, which
//! presses Spotify's. Spotify is only looked at when the song changes, and
//! the button is pressed the way a screen reader presses it: nothing is
//! clicked, and Spotify's window is not brought up. The event name and shape
//! must match `src/lib/events.ts`.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};

use crate::search::OpenAnswer;

const DJ_EVENT: &str = "player:dj";
/// Spotify's program, whose window holds the button.
const SPOTIFY_PROGRAM: &str = "Spotify.exe";
/// When Spotify is looked at after the song changed: soon, and once more in
/// case it was slow to change its bar.
const LOOK_AFTER: [Duration; 2] = [Duration::from_millis(1500), Duration::from_millis(5000)];

#[derive(Default)]
pub struct Dj {
    /// Whether Spotify showed the DJ's button when last looked.
    on: AtomicBool,
    /// Which look is the latest, so an older one finishing late changes nothing.
    looks: AtomicU64,
}

/// Whether the player should show the DJ's button now.
pub fn on(app: &AppHandle) -> bool {
    app.state::<Dj>().on.load(Ordering::Relaxed)
}

/// The song changed. `in_spotify` says whether it plays in Spotify: only then
/// is Spotify looked at, a moment later, for the DJ's button.
pub fn song_changed(app: &AppHandle, in_spotify: bool) {
    let dj = app.state::<Dj>();
    let look = dj.looks.fetch_add(1, Ordering::Relaxed) + 1;
    if !in_spotify {
        tell(app, false);
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let mut waited = Duration::ZERO;
        for after in LOOK_AFTER {
            std::thread::sleep(after - waited);
            waited = after;
            let shown = shown_in_spotify();
            if app.state::<Dj>().looks.load(Ordering::Relaxed) != look {
                return;
            }
            tell(&app, shown);
            if shown {
                return;
            }
        }
    });
}

fn tell(app: &AppHandle, on: bool) {
    if app.state::<Dj>().on.swap(on, Ordering::Relaxed) != on {
        let _ = app.emit(DJ_EVENT, on);
    }
}

/// Whether Spotify shows the DJ's button. A test copy that writes its links
/// down (`APP_OPEN_LOG`) never looks at the real Spotify.
fn shown_in_spotify() -> bool {
    #[cfg(debug_assertions)]
    if std::env::var_os("APP_OPEN_LOG").is_some() {
        return false;
    }
    #[cfg(windows)]
    return app_core::open::dj_button(SPOTIFY_PROGRAM, false).unwrap_or_else(|error| {
        eprintln!("could not look for the DJ's button: {error}");
        false
    });
    #[cfg(not(windows))]
    false
}

/// The player's DJ button was pressed: Spotify's own is pressed.
#[tauri::command(async)]
pub fn player_dj_button(app: AppHandle) -> OpenAnswer {
    #[cfg(debug_assertions)]
    if std::env::var_os("APP_OPEN_LOG").is_some() {
        return OpenAnswer { opened: false, said: "A test copy presses nothing in Spotify.".into() };
    }
    #[cfg(windows)]
    let pressed = app_core::open::dj_button(SPOTIFY_PROGRAM, true);
    #[cfg(not(windows))]
    let pressed: Result<bool, String> = Ok(false);
    match pressed {
        Ok(true) => OpenAnswer { opened: true, said: String::new() },
        Ok(false) => {
            tell(&app, false);
            OpenAnswer { opened: false, said: "DJ X is not on in Spotify.".into() }
        }
        Err(error) => {
            eprintln!("could not press the DJ's button: {error}");
            OpenAnswer { opened: false, said: "Spotify's DJ button could not be pressed.".into() }
        }
    }
}
