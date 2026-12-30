#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cache;
#[cfg_attr(not(windows), allow(dead_code, unused_imports, unused_variables))]
mod cast;
#[cfg_attr(not(windows), allow(dead_code, unused_imports, unused_variables))]
mod dj;
mod companion;
mod engine;
mod feed;
#[cfg(target_os = "macos")]
mod frame;
mod icon;
mod link;
mod lyrics;
#[cfg(target_os = "macos")]
mod menu;
mod overlays;
mod player;
mod pool;
#[cfg_attr(not(windows), allow(dead_code, unused_imports, unused_variables))]
mod search;
mod sleep;
#[cfg_attr(not(windows), allow(dead_code, unused_imports, unused_variables))]
mod sound;
mod stage;
mod tray;
mod update;
mod wallpaper;
mod welcome;

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use app_core::{
    audio::SystemAudioTap,
    media::{MediaEvent, MediaSource, Session, SystemMediaSource},
    power::{PowerFacts, PowerSource, SystemPowerSource},
    settings::{self, Settings},
    state::State,
};
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};

/// Settings held in managed state for the rest of the app.
pub struct SettingsState(pub Mutex<Settings>);

/// What is playing and which session is followed, shared with the tray.
pub struct MediaState(pub Mutex<State>);

/// What the system says about power and full screen, as last heard.
pub struct PowerState(pub Mutex<PowerFacts>);

/// The power facts as last heard; the safe guess when they cannot be read.
pub fn power_facts(app: &AppHandle) -> PowerFacts {
    app.state::<PowerState>().0.lock().map(|facts| facts.clone()).unwrap_or_default()
}

/// Whether safe mode, for children, is on. When the settings cannot be
/// read it is taken as on, the safer guess.
pub fn safe_mode(app: &AppHandle) -> bool {
    app.state::<SettingsState>().0.lock().map(|settings| settings.safe_mode).unwrap_or(true)
}

/// When the app started; the state's clock counts from here.
struct Clock(Instant);

/// How every window's page runs. Windows slows the timers of a page it thinks
/// is out of sight, and after five minutes wakes them only once a minute,
/// which can leave the lyrics behind the song; these keep them on time. The first three features are what Tauri turns off by itself. Every
/// window must be given the same, or the second one does not open.
pub const BROWSER_ARGS: &str = concat!(
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,IntensiveWakeUpThrottling",
    " --disable-background-timer-throttling",
);

/// What every window's page needs on this system beyond `BROWSER_ARGS`.
pub trait ForThisSystem {
    fn for_this_system(self) -> Self;
}

impl ForThisSystem for tauri::WebviewWindowBuilder<'_, tauri::Wry, AppHandle> {
    /// On a Mac: timers on time also in a page out of sight, and where the
    /// page for YouTube's player is. Nothing elsewhere.
    #[cfg(target_os = "macos")]
    fn for_this_system(self) -> Self {
        let builder = self.background_throttling(tauri::utils::config::BackgroundThrottlingPolicy::Disabled);
        match frame::home() {
            Some(home) => builder.initialization_script(format!("window.__VIDEO_HOME__ = \"{home}\";")),
            None => builder,
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn for_this_system(self) -> Self {
        self
    }
}

/// Milliseconds since the app started.
pub fn now_ms(app: &AppHandle) -> u64 {
    app.state::<Clock>().0.elapsed().as_millis() as u64
}

/// What wakes the thread that keeps the lights, the listening and the tray in
/// line with the state.
pub enum Wake {
    /// The system reported new media sessions.
    Media(Vec<Session>),
    /// The power source, Energy Saver or what is full screen changed.
    Power(PowerFacts),
    /// The state was changed elsewhere (the tray); look at it again.
    Look,
    /// A browser tab, or the in-app player, said something new about its song.
    Companion,
}

/// Lets other parts of the app wake that thread.
pub struct Waker(pub Mutex<Sender<Wake>>);

fn main() {
    #[allow(unused_mut)]
    let mut context = tauri::generate_context!();
    // For testing beside an installed copy: another identifier gives the test
    // copy its own settings folder and its own one-copy-at-a-time lock.
    #[cfg(debug_assertions)]
    if let Ok(id) = std::env::var("APP_TEST_ID") {
        context.config_mut().identifier = id;
    }
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.menu(menu::build).on_menu_event(menu::chosen);
    let app = builder
        // A second launch does nothing visible.
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .invoke_handler(tauri::generate_handler![
            feed::light_state,
            lyrics::lyrics_state,
            lyrics::nudge_lyrics,
            lyrics::lyrics_arranged,
            player::player_state,
            player::player_command,
            player::player_volume,
            player::player_set_volume,
            player::player_shape,
            player::player_source,
            player::player_setting,
            search::player_search,
            search::player_open,
            search::player_album,
            search::player_album_open,
            search::player_pool,
            search::player_playlists,
            search::player_playlist,
            search::player_playlist_open,
            search::player_history,
            search::player_resume,
            search::player_forget,
            search::player_dj,
            dj::player_dj_button,
            search::player_typing,
            wallpaper::wallpaper_state,
            welcome::welcome_state,
            welcome::welcome_startup,
            welcome::welcome_extension,
            welcome::welcome_close,
            stage::stage_close,
            sleep::stage_sleep_off,
            stage::stage_video,
            stage::stage_video_timeline,
            cast::stage_cast,
            cast::stage_cast_state,
            tray::settings_menu,
            tray::settings_wanted,
            tray::settings_choose,
            sound::sound_state,
            sound::sound_change,
            engine::engine_ready,
            engine::engine_report,
            engine::engine_skipped
        ])
        .setup(|app| {
            let path = app.path().app_config_dir()?.join("settings.json");
            let settings = settings::load(&path);
            if let Ok(dir) = app.path().app_cache_dir() {
                cache::start(dir.join("cache"));
            }
            app.manage(Clock(Instant::now()));
            app.manage(MediaState(Mutex::new(State::new(settings.followed_source.clone()))));
            app.manage(SettingsState(Mutex::new(settings)));
            sound::start(app.handle());
            app.manage(PowerState(Mutex::new(PowerFacts::default())));
            app.manage(overlays::Overlays::default());
            app.manage(icon::Icon::default());
            app.manage(lyrics::Lyrics::default());
            lyrics::keep_in_step(app.handle());
            app.manage(player::Player::default());
            app.manage(dj::Dj::default());
            app.manage(search::Search::load(app.handle()));
            app.manage(sleep::Sleep::default());
            app.manage(companion::Companion::default());
            app.manage(engine::Engine::default());
            app.manage(pool::PoolState::default());
            // Whether the friend is signed in to the pool, once the windows are there.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(5));
                pool::check(&handle);
            });
            app.manage(wallpaper::Wallpaper::default());
            app.manage(feed::Feed::new(Box::new(SystemAudioTap::new())));
            tray::install(app)?;
            link::sync(app.handle());

            // The system's media events are passed on to one thread, which the
            // tray can wake too.
            let (wake_tx, wake_rx) = mpsc::channel();
            let (media_tx, media_rx) = mpsc::channel();
            SystemMediaSource::new().subscribe(media_tx);
            let forward = wake_tx.clone();
            std::thread::spawn(move || {
                for MediaEvent::Changed(sessions) in media_rx {
                    if forward.send(Wake::Media(sessions)).is_err() {
                        break;
                    }
                }
            });
            // So are the system's power and full-screen notices.
            let (power_tx, power_rx) = mpsc::channel();
            SystemPowerSource::new().subscribe(power_tx);
            let forward = wake_tx.clone();
            std::thread::spawn(move || {
                for facts in power_rx {
                    if forward.send(Wake::Power(facts)).is_err() {
                        break;
                    }
                }
            });
            app.manage(Waker(Mutex::new(wake_tx)));
            let handle = app.handle().clone();
            std::thread::spawn(move || follow(handle, wake_rx));
            welcome::open_if_first_run(app.handle());
            update::start(app.handle());
            Ok(())
        })
        .build(context)
        .expect("failed to build the app");

    app.run(|app, event| match event {
        // The app lives in the tray with zero windows; only an explicit exit
        // (code is Some) from the Quit item may end it.
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => menu::dock_clicked(app),
        RunEvent::WindowEvent { event: WindowEvent::ScaleFactorChanged { .. }, .. } => {
            overlays::sync(app)
        }
        _ => {}
    });
}

/// Folds what happens into the state, then brings what the lights are fed, the
/// icon, the lyrics, the windows themselves and the tray in line with it. It sleeps until something
/// happens; only while the ten seconds after the music stopped are running does
/// it also wake by itself, once, when they are up.
fn follow(app: AppHandle, wakes: Receiver<Wake>) {
    loop {
        let countdown = app
            .state::<MediaState>()
            .0
            .lock()
            .ok()
            .and_then(|state| state.idle_at())
            .map(|at| at.saturating_sub(now_ms(&app)))
            .filter(|left| *left > 0);
        let wake = match countdown {
            Some(left) => match wakes.recv_timeout(Duration::from_millis(left)) {
                Ok(wake) => Some(wake),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            },
            None => match wakes.recv() {
                Ok(wake) => Some(wake),
                Err(_) => return,
            },
        };

        // Listening for the browser starts and stops with its setting.
        let companion_changed = companion::sync(&app);
        let sessions = match wake {
            Some(Wake::Media(sessions)) => Some(companion::hear(&app, sessions)),
            Some(Wake::Companion) => Some(companion::again(&app)),
            Some(Wake::Power(facts)) => {
                if let Ok(mut current) = app.state::<PowerState>().0.lock() {
                    *current = facts;
                }
                None
            }
            Some(Wake::Look) | None => None,
        };
        let sessions = sessions
            .or_else(|| companion_changed.then(|| companion::again(&app)))
            .map(|sessions| engine::fold(&app, sessions));
        let mut menu_changed = false;
        if let Some(sessions) = sessions {
            let now = now_ms(&app);
            let media = app.state::<MediaState>();
            let mut state = media.0.lock().expect("state lock poisoned");
            let before = tray::session_labels(&state);
            let followed_changed = state.update(sessions, now);
            menu_changed = followed_changed || before != tray::session_labels(&state);
        }
        feed::sync(&app);
        icon::sync(&app);
        lyrics::sync(&app);
        player::sync(&app);
        search::sync(&app);
        sleep::sync(&app);
        wallpaper::sync(&app);
        // Every wake re-checks the windows, so a display plugged in or removed
        // is picked up without a timer of our own.
        overlays::sync(&app);
        if menu_changed {
            tray::refresh(&app);
        }
    }
}
