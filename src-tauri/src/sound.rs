//! The Sound sheet's side in the app: what the sheet shows, the changes it
//! asks for, a thread that writes them into Equalizer APO's folder once
//! the changes have stopped for a moment, and one that plays Also play on.

use std::path::PathBuf;
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use app_core::settings;
use app_core::sound::mirror::{self, Retries, RouteStatus};
use app_core::sound::{self, apo, presets, Fx, Output, Sound, SoundChange};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::SettingsState;

/// Told to the pages after every change, with the sheet's view.
const CHANGED_EVENT: &str = "sound-changed";
/// The settings' "Sound..." line: the big screen opens the sheet.
pub const OPEN_EVENT: &str = "sound-open";
/// How long the changes must stop before the files are written.
const QUIET: Duration = Duration::from_millis(150);
/// How often Also play on looks at the devices again while it is on.
const EVERY: Duration = Duration::from_secs(2);

/// What the sheet shows.
#[derive(Serialize, Clone, Debug)]
pub struct SoundView {
    pub sound: Sound,
    /// The playback devices that are on.
    pub outputs: Vec<Output>,
    /// "missing", "not-attached" (not on the chosen device) or "ready".
    pub apo: &'static str,
    pub rigcontrol: RigControl,
    /// The built-in presets' names, in order.
    pub presets: Vec<String>,
    /// Why the last write failed, while it still does.
    pub problem: Option<String>,
    /// The sheet as filters, for its curve.
    pub fx: Fx,
    pub also: AlsoView,
}

/// Also play on, as the sheet shows it.
#[derive(Serialize, Clone, Debug, Default)]
pub struct AlsoView {
    /// The outputs it can copy to: every real one but the source, by name.
    pub choices: Vec<Output>,
    /// Each ticked output's state.
    pub statuses: Vec<RouteStatus>,
    /// While switched on but not playing: why.
    pub why_not: Option<String>,
    pub notes: Vec<String>,
}

/// What the player thread last did, for the sheet.
#[derive(Default, Clone, PartialEq)]
struct Playing {
    outputs: Vec<String>,
    retries: Retries,
    /// The source failed and is being tried again.
    source_failing: bool,
    /// Why nothing can play at all (a debug build), if so.
    blocked: Option<String>,
}

/// RigControl's own equaliser, in the same folder.
#[derive(Serialize, Clone, Copy, Debug, Default)]
pub struct RigControl {
    /// It is loaded and changes the sound too.
    pub on: bool,
    /// Its bands can be read, for "Start from RigControl's equaliser".
    pub importable: bool,
}

/// What the app knows about the sound, kept between calls.
#[derive(Default)]
pub struct SoundState {
    /// Counts the changes; the writer catches up to it.
    asked: Mutex<u64>,
    wake: Condvar,
    /// What was last found about the devices and Equalizer APO.
    found: Mutex<Found>,
    problem: Mutex<Option<String>>,
    /// Counts the changes; the player thread looks at each.
    nudges: Mutex<u64>,
    nudged: Condvar,
    playing: Mutex<Playing>,
}

#[derive(Default, Clone)]
struct Found {
    outputs: Vec<Output>,
    #[cfg(windows)]
    apo: Option<sound::windows::Apo>,
}

/// The sheet's changes that need more than the settings: reading
/// RigControl's file.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum Reading {
    ImportRigControl,
}

/// Starts the writer, which brings the files in line once now and after
/// every change.
pub fn start(app: &AppHandle) {
    app.manage(SoundState::default());
    let handle = app.clone();
    std::thread::spawn(move || write_when_quiet(&handle));
    #[cfg(windows)]
    {
        let handle = app.clone();
        std::thread::spawn(move || play_on(&handle));
    }
    changed(app);
}

/// The sheet as it is now, the devices looked up again.
#[tauri::command(async)]
pub fn sound_state(app: AppHandle) -> SoundView {
    look(&app);
    let mut first = false;
    if let Ok(mut settings) = app.state::<SettingsState>().0.lock() {
        if settings.sound.device.is_none() {
            // The first time: the speakers Windows plays on now.
            settings.sound.device = default_output();
            first = settings.sound.device.is_some();
        }
    }
    if first {
        changed(&app);
    }
    view(&app)
}

/// One change from the sheet. Refused changes leave the reason as the
/// problem line.
#[tauri::command(async)]
pub fn sound_change(app: AppHandle, change: serde_json::Value) -> SoundView {
    let outcome = if let Ok(Reading::ImportRigControl) = serde_json::from_value::<Reading>(change.clone()) {
        import_rigcontrol(&app)
    } else {
        match serde_json::from_value::<SoundChange>(change) {
            Ok(change) => edit(&app, |sound| sound::change(sound, change)),
            Err(_) => Err("That change isn't one the sheet makes."),
        }
    };
    if let Err(why) = outcome {
        set_problem(&app, Some(why.to_string()));
    }
    let view = view(&app);
    let _ = app.emit(CHANGED_EVENT, &view);
    view
}

/// The sound changed in the settings by another way (a reset): written
/// again, and the pages told.
pub fn changed(app: &AppHandle) {
    let state = app.state::<SoundState>();
    if let Ok(mut asked) = state.asked.lock() {
        *asked += 1;
    }
    state.wake.notify_one();
    if let Ok(mut nudges) = state.nudges.lock() {
        *nudges += 1;
    }
    state.nudged.notify_one();
}

/// Tells the pages the sheet's view, e.g. after a reset.
pub fn tell(app: &AppHandle) {
    let handle = app.clone();
    std::thread::spawn(move || {
        let view = view(&handle);
        let _ = handle.emit(CHANGED_EVENT, &view);
    });
}

fn edit(app: &AppHandle, make: impl FnOnce(&mut Sound) -> Result<(), &'static str>) -> Result<(), &'static str> {
    let settings = app.state::<SettingsState>();
    let result = match settings.0.lock() {
        Ok(mut settings) => make(&mut settings.sound),
        Err(_) => Err("The settings can't be changed now."),
    };
    if result.is_ok() {
        set_problem(app, None);
        changed(app);
    }
    result
}

fn import_rigcontrol(app: &AppHandle) -> Result<(), &'static str> {
    let text = folder().and_then(|dir| std::fs::read_to_string(dir.join(apo::RIGCONTROL_FILE)).ok());
    let imported = text.as_deref().and_then(apo::read_rigcontrol).ok_or("RigControl's equaliser couldn't be read.")?;
    edit(app, |sound| {
        sound::import(sound, &imported);
        Ok(())
    })
}

fn set_problem(app: &AppHandle, problem: Option<String>) {
    if let Ok(mut current) = app.state::<SoundState>().problem.lock() {
        *current = problem;
    }
}

fn view(app: &AppHandle) -> SoundView {
    let sound = app.state::<SettingsState>().0.lock().map(|s| s.sound.clone()).unwrap_or_default();
    let state = app.state::<SoundState>();
    let found = state.found.lock().map(|found| found.clone()).unwrap_or_default();
    let problem = state.problem.lock().ok().and_then(|problem| problem.clone());
    let playing = state.playing.lock().map(|playing| playing.clone()).unwrap_or_default();
    let also = also_view(&sound, &found, &playing);
    SoundView {
        also,
        apo: apo_status(&found, sound.device.as_deref()),
        rigcontrol: rigcontrol(),
        presets: presets::built_in().into_iter().map(|preset| preset.name).collect(),
        outputs: found.outputs,
        fx: Fx::from(&sound),
        sound,
        problem,
    }
}

/// Also play on as it is now: the plan for the sound and the devices, with
/// what the player thread managed.
fn also_view(sound: &Sound, found: &Found, playing: &Playing) -> AlsoView {
    let plan = mirror::plan(sound, &found.outputs, &attached(found));
    let mut retries = playing.retries.clone();
    if playing.source_failing {
        for route in &plan.routes {
            retries.failed(&route.id, 0);
        }
    }
    AlsoView {
        choices: mirror::choices(&found.outputs, sound.device.as_deref()).into_iter().cloned().collect(),
        statuses: mirror::statuses(&plan, &playing.outputs, &retries),
        why_not: if sound.also_on { playing.blocked.clone().or(plan.why_not) } else { None },
        notes: plan.notes,
    }
}

#[cfg(windows)]
fn attached(found: &Found) -> Vec<String> {
    found.apo.as_ref().map(|apo| apo.attached.clone()).unwrap_or_default()
}

#[cfg(not(windows))]
fn attached(_: &Found) -> Vec<String> {
    Vec::new()
}

/// Whether Also play on may open the devices. A debug build (a test copy)
/// never plays on a real output unless APP_PLAY_ON is set.
fn may_play() -> bool {
    !cfg!(debug_assertions) || std::env::var_os("APP_PLAY_ON").is_some()
}

/// The player thread: brings the streams in line with the plan every 2 s
/// while Also play on is on, and at once after every change. An output that
/// fails is tried again after 1 s, then longer, up to 30 s, and at once when
/// the devices change; losing the source stops them all.
#[cfg(windows)]
fn play_on(app: &AppHandle) {
    use sound::windows::Mirror;

    let state = app.state::<SoundState>();
    let clock = Instant::now();
    let mut mirror: Option<Mirror> = None;
    let mut retries = Retries::default();
    let mut source_retries = Retries::default();
    let mut devices: Vec<String> = Vec::new();
    let mut looked: Option<Instant> = None;
    let mut seen = 0_u64;
    loop {
        // Wait for a change, or for the next look or try while it plays.
        {
            let on = mirror.is_some() || app.state::<SettingsState>().0.lock().is_ok_and(|s| s.sound.also_on);
            let now = clock.elapsed().as_millis() as u64;
            let next_try = [retries.next_try(), source_retries.next_try()].into_iter().flatten().min();
            let wait = next_try.map_or(EVERY, |at| EVERY.min(Duration::from_millis(at.saturating_sub(now).max(50))));
            let Ok(mut nudges) = state.nudges.lock() else { return };
            if *nudges == seen {
                nudges = if on {
                    match state.nudged.wait_timeout(nudges, wait) {
                        Ok((nudges, _)) => nudges,
                        Err(_) => return,
                    }
                } else {
                    match state.nudged.wait_while(nudges, |nudges| *nudges == seen) {
                        Ok(nudges) => nudges,
                        Err(_) => return,
                    }
                };
            }
            seen = *nudges;
        }
        let Some(sound) = app.state::<SettingsState>().0.lock().ok().map(|s| s.sound.clone()) else { return };
        let mut now_playing = Playing::default();
        if !sound.also_on {
            mirror = None;
            retries = Retries::default();
            source_retries = Retries::default();
        } else if !may_play() {
            mirror = None;
            now_playing.blocked = Some("A test copy doesn't play on real outputs (APP_PLAY_ON isn't set).".into());
        } else {
            // A slider dragged fast changes many times a second: the devices
            // are looked at again only every 2 s.
            if looked.is_none_or(|at| at.elapsed() >= EVERY) {
                look(app);
                looked = Some(Instant::now());
            }
            let found = state.found.lock().map(|found| found.clone()).unwrap_or_default();
            let now = clock.elapsed().as_millis() as u64;
            let mut ids: Vec<String> = found.outputs.iter().map(|output| output.id.clone()).collect();
            ids.sort();
            if ids != devices {
                retries.retry_now(now);
                source_retries.retry_now(now);
                devices = ids;
            }
            let plan = mirror::plan(&sound, &found.outputs, &attached(&found));
            let wanted = plan.source.clone().filter(|_| plan.active());
            if let Some(running) = &mirror {
                let failure = running.source_failure();
                if let Some(why) = &failure {
                    eprintln!("Also play on: the source stopped: {why}");
                    source_retries.failed(running.source(), now);
                }
                if failure.is_some() || !wanted.as_deref().is_some_and(|id| id.eq_ignore_ascii_case(running.source())) {
                    mirror = None;
                }
            }
            if let (None, Some(source)) = (&mirror, &wanted) {
                if source_retries.may_try(source, now) {
                    match Mirror::start(source) {
                        Ok(started) => {
                            source_retries.succeeded(source);
                            mirror = Some(started);
                        }
                        Err(why) => {
                            eprintln!("Also play on: couldn't listen to the source: {why}");
                            source_retries.failed(source, now);
                        }
                    }
                }
            }
            if let Some(running) = &mut mirror {
                for (id, why) in running.take_failed() {
                    eprintln!("Also play on: an output stopped: {why}");
                    retries.failed(&id, now);
                }
                for id in running.playing() {
                    if !plan.routes.iter().any(|route| route.id.eq_ignore_ascii_case(&id)) {
                        running.remove_route(&id);
                    }
                }
                for route in &plan.routes {
                    if running.has_route(&route.id) {
                        running.update_route(&route.id, route.delay_ms, route.volume);
                    } else if retries.may_try(&route.id, now) {
                        match running.add_route(&route.id, route.delay_ms, route.volume) {
                            Ok(()) => retries.succeeded(&route.id),
                            Err(why) => {
                                eprintln!("Also play on: couldn't play on an output: {why}");
                                retries.failed(&route.id, now);
                            }
                        }
                    }
                }
                now_playing.outputs = running.playing();
            }
            let route_ids: Vec<String> = plan.routes.iter().map(|route| route.id.clone()).collect();
            retries.keep_only(&route_ids);
            now_playing.retries = retries.clone();
            now_playing.source_failing = wanted.as_deref().is_some_and(|id| source_retries.is_failing(id));
        }
        let told = state.playing.lock().map(|mut kept| {
            let differs = *kept != now_playing;
            *kept = now_playing;
            differs
        });
        if told.unwrap_or(false) {
            tell(app);
        }
    }
}

/// Looks the devices and Equalizer APO up again.
fn look(app: &AppHandle) {
    let found = find();
    if let Ok(mut kept) = app.state::<SoundState>().found.lock() {
        *kept = found;
    }
}

#[cfg(windows)]
fn find() -> Found {
    Found { outputs: sound::windows::outputs(), apo: sound::windows::find_apo() }
}

#[cfg(not(windows))]
fn find() -> Found {
    Found::default()
}

#[cfg(windows)]
fn default_output() -> Option<String> {
    sound::windows::default_output()
}

#[cfg(not(windows))]
fn default_output() -> Option<String> {
    None
}

#[cfg(windows)]
fn apo_status(found: &Found, device: Option<&str>) -> &'static str {
    match &found.apo {
        None => "missing",
        Some(apo) if device.is_some_and(|id| apo.is_attached(id)) => "ready",
        Some(_) => "not-attached",
    }
}

#[cfg(not(windows))]
fn apo_status(_: &Found, _: Option<&str>) -> &'static str {
    "missing"
}

/// Where iMusela writes. A release build: Equalizer APO's config folder. A
/// debug build never writes there: only to APP_APO_DIR when it is given.
fn folder() -> Option<PathBuf> {
    if cfg!(debug_assertions) {
        return std::env::var_os("APP_APO_DIR").map(PathBuf::from);
    }
    #[cfg(windows)]
    {
        sound::windows::find_apo().map(|apo| apo.config_dir)
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// RigControl's equaliser, read from the folder (never written).
fn rigcontrol() -> RigControl {
    let Some(dir) = folder() else {
        return RigControl::default();
    };
    let config = std::fs::read_to_string(dir.join(apo::CONFIG_FILE)).unwrap_or_default();
    let Ok(text) = std::fs::read_to_string(dir.join(apo::RIGCONTROL_FILE)) else {
        return RigControl::default();
    };
    RigControl {
        on: apo::includes(&config, apo::RIGCONTROL_FILE) && apo::is_active(&text),
        importable: apo::read_rigcontrol(&text).is_some(),
    }
}

/// The writer: waits for a change, waits for the changes to stop, then
/// saves the settings and writes the files.
fn write_when_quiet(app: &AppHandle) {
    let state = app.state::<SoundState>();
    let mut done = 0_u64;
    loop {
        let Ok(mut asked) = state.asked.lock() else { return };
        while *asked == done {
            asked = match state.wake.wait(asked) {
                Ok(asked) => asked,
                Err(_) => return,
            };
        }
        // Then until nothing more is asked for a moment.
        let mut seen = *asked;
        loop {
            asked = match state.wake.wait_timeout(asked, QUIET) {
                Ok((asked, _)) => asked,
                Err(_) => return,
            };
            if *asked == seen {
                break;
            }
            seen = *asked;
        }
        done = seen;
        drop(asked);
        write(app);
    }
}

fn write(app: &AppHandle) {
    let Some(snapshot) = app.state::<SettingsState>().0.lock().ok().map(|s| s.clone()) else {
        return;
    };
    if let Ok(dir) = app.path().app_config_dir() {
        if let Err(error) = settings::save(&dir.join("settings.json"), &snapshot) {
            eprintln!("could not save settings: {error}");
        }
    }
    look(app);
    let Some(dir) = folder() else {
        return;
    };
    let found = app.state::<SoundState>().found.lock().map(|found| found.clone()).unwrap_or_default();
    let sound = &snapshot.sound;
    let output = found.outputs.iter().find(|output| Some(&output.id) == sound.device.as_ref());
    let attached = apo_status(&found, sound.device.as_deref()) == "ready";
    let problem = match app_core::sound::files::apply(&dir, sound, output, attached) {
        Ok(_) => None,
        Err(error) => Some(format!("Couldn't write to Equalizer APO's folder: {error}")),
    };
    let was = app.state::<SoundState>().problem.lock().ok().and_then(|p| p.clone());
    if was != problem {
        set_problem(app, problem);
        tell(app);
    }
}
