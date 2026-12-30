//! The sleep timer, from the tray: pauses the music after a while, or when
//! the song playing ends. The timing is `app_core::sleep`.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use app_core::media::Command;
use app_core::sleep::{SleepChoice, SleepTimer, MORE_MS};
use tauri::{AppHandle, Manager};

use crate::{lyrics::wall_ms, now_ms, tray, MediaState, Wake, Waker};

#[derive(Default)]
pub struct Sleep {
    timer: Mutex<SleepTimer>,
    /// Counts the choices made, so a wait for an older one does nothing.
    chosen: AtomicU64,
    /// When minutes chosen are due, in milliseconds since 1970, for the big
    /// screen to count down to.
    until_wall_ms: AtomicU64,
    /// The timer has paused the music, and it has not played since: the big
    /// screen says so.
    slept: AtomicBool,
}

/// What the big screen shows of the timer: when it pauses (milliseconds since
/// 1970), that it pauses at the end of the song, and that it has paused.
pub fn shown(app: &AppHandle) -> (Option<u64>, bool, bool) {
    let sleep = app.state::<Sleep>();
    let slept = sleep.slept.load(Ordering::Relaxed);
    match choice(app) {
        SleepChoice::Minutes(_) => (Some(sleep.until_wall_ms.load(Ordering::Relaxed)), false, slept),
        SleepChoice::EndOfSong => (None, true, slept),
        SleepChoice::Off => (None, false, slept),
    }
}

/// Brings the pages in line (the big screen's countdown), on the thread that does that.
fn tell(app: &AppHandle) {
    if let Ok(waker) = app.state::<Waker>().0.lock() {
        let _ = waker.send(Wake::Look);
    }
    tray::refresh(app);
}

/// What the timer is set to, for the tray.
pub fn choice(app: &AppHandle) -> SleepChoice {
    app.state::<Sleep>().timer.lock().map(|timer| timer.choice()).unwrap_or_default()
}

/// The song playing now, by its names; `None` between songs.
fn song_now(app: &AppHandle) -> Option<String> {
    let media = app.state::<MediaState>();
    let state = media.0.lock().ok()?;
    let track = state.current()?.track.as_ref()?;
    (!track.title.is_empty()).then(|| format!("{}|{}|{}", track.title, track.artist, track.album))
}

/// Where the song playing is now, its length, and whether it plays: for a
/// song that the player repeats.
fn heard_now(app: &AppHandle) -> Option<(u64, Option<u64>, bool)> {
    let media = app.state::<MediaState>();
    let state = media.0.lock().ok()?;
    let session = state.current()?;
    let length = session.track.as_ref()?.duration_ms;
    // Players say where they are now and then: where it is now is that, plus the time since.
    let since = match (session.playing, session.position_stamp_ms) {
        (true, Some(stamp)) => wall_ms().saturating_sub(stamp),
        _ => 0,
    };
    Some((session.position_ms + since, length, session.playing))
}

/// The user chose in the tray.
pub fn set(app: &AppHandle, choice: SleepChoice) {
    let song = song_now(app);
    let heard = heard_now(app);
    let sleep = app.state::<Sleep>();
    let left = sleep.timer.lock().ok().and_then(|mut timer| {
        timer.set(choice, now_ms(app), song.as_deref());
        if let Some((position, length, playing)) = heard {
            timer.heard(now_ms(app), position, length, playing);
        }
        timer.left_ms(now_ms(app))
    });
    sleep.slept.store(false, Ordering::Relaxed);
    wait(app, left);
}

/// "15 more minutes" in the tray: minutes running are pushed back.
pub fn more(app: &AppHandle) {
    let sleep = app.state::<Sleep>();
    let left = sleep.timer.lock().ok().and_then(|mut timer| {
        timer.extend(MORE_MS, now_ms(app)).then(|| timer.left_ms(now_ms(app))).flatten()
    });
    if left.is_some() {
        wait(app, left);
    }
}

/// Counts down `left` (minutes chosen or pushed back), for the big screen and
/// on a thread of its own; a later choice makes an earlier wait do nothing.
fn wait(app: &AppHandle, left: Option<u64>) {
    let sleep = app.state::<Sleep>();
    let chosen = sleep.chosen.fetch_add(1, Ordering::Relaxed) + 1;
    sleep.until_wall_ms.store(left.map_or(0, |left| wall_ms() + left), Ordering::Relaxed);
    if let Some(left) = left {
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(left));
            if app.state::<Sleep>().chosen.load(Ordering::Relaxed) == chosen {
                sync(&app);
            }
        });
    }
    tell(app);
}

/// The big screen's countdown was clicked: the timer stops.
#[tauri::command(async)]
pub fn stage_sleep_off(app: AppHandle) {
    set(&app, SleepChoice::Off);
}

/// Pauses the music if the timer is due. Call after every change to the
/// media state, off the main thread.
pub fn sync(app: &AppHandle) {
    let song = song_now(app);
    let heard = heard_now(app);
    let sleep = app.state::<Sleep>();
    let due = sleep.timer.lock().is_ok_and(|mut timer| {
        if let Some((position, length, playing)) = heard {
            timer.heard(now_ms(app), position, length, playing);
        }
        timer.due(now_ms(app), song.as_deref())
    });
    let playing = app.state::<MediaState>().0.lock().ok().and_then(|state| {
        state.current().filter(|session| session.playing).map(|session| session.id.clone())
    });
    if !due {
        // Music playing again after the timer paused it: the big screen stops saying so.
        if playing.is_some() && sleep.slept.swap(false, Ordering::Relaxed) {
            tell(app);
        }
        return;
    }
    sleep.slept.store(true, Ordering::Relaxed);
    if playing.as_deref().is_some_and(crate::engine::is_engine) {
        crate::engine::command(app, Command::Pause);
    }
    // Asking waits for the system's answer: on a thread of its own.
    if let Some(id) = playing.filter(|id| !crate::engine::is_engine(id)) {
        let app = app.clone();
        std::thread::spawn(move || {
            if let Err(error) = crate::companion::press(&app, &id, Command::Pause) {
                eprintln!("the sleep timer could not pause: {error}");
            }
        });
    }
    tell(app);
}
