use app_core::{
    displays::{lyrics_display, Display},
    media::{source_app_from_id, Session, SourceApp},
    settings::{self, CalmMode, LyricsLines, LyricsSide, LyricsSize, Settings},
    state::State,
};
use app_core::sleep::{SleepChoice, CHOICES};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{
    tray::{MouseButtonState, TrayIconBuilder, TrayIconEvent},
    App, AppHandle, Emitter, Manager,
};

use crate::{now_ms, overlays, stage, welcome, MediaState, SettingsState, Wake, Waker};

pub const TRAY_ID: &str = "main";
pub const QUIT_ID: &str = "quit";
const AUTOMATIC_ID: &str = "auto";
const SOURCE_PREFIX: &str = "src:";
const LIGHT_ID: &str = "light";
const CALM_AUTO_ID: &str = "calm:auto";
const CALM_ALWAYS_ID: &str = "calm:always";
const CALM_NEVER_ID: &str = "calm:never";
const SPARKS_ID: &str = "light:sparks";
const STEP_ASIDE_ID: &str = "step-aside";
const COVER_ICON_ID: &str = "cover-icon";
const LYRICS_ID: &str = "lyrics";
const LYRICS_DISPLAY_PREFIX: &str = "lyr:";
const PLAYER_ID: &str = "player";
const COMPANION_ID: &str = "companion";
/// Signing in to the owner's pool site, and out again.
const POOL_SIGN_IN_ID: &str = "pool:sign-in";
const POOL_SIGN_OUT_ID: &str = "pool:sign-out";
const WALLPAPER_ID: &str = "wallpaper";
const STARTUP_ID: &str = "startup";
const STARTUP_LABEL: &str = if cfg!(target_os = "macos") { "Open when I sign in" } else { "Start with Windows" };
const CAST_ID: &str = "cast";
const TV_LINK_ID: &str = "tv-link";
const TV_LINK_LABEL: &str = "Big screen in a TV's browser (not encrypted)";
/// The TV link is not encrypted yet: what that means, shown while it is on.
const TV_LINK_WARNING: &str = "Not encrypted: others on your Wi-Fi could see what plays";
const DEEPER_ID: &str = "lyrics-deeper";
const SYNC_ID: &str = "lyrics-sync";
const SAFE_ID: &str = "safe-mode";
/// Opens the Sound sheet on the big screen.
const SOUND_ID: &str = "sound";
/// The About menu's pages, each opened in the browser: (id, label, page).
pub const ABOUT_PAGES: [(&str, &str, &str); 7] = [
    ("about-help", "Help", app_core::open::HELP_PAGE),
    ("about-keys", "Keyboard shortcuts", app_core::open::KEYS_PAGE),
    ("about-project", "iMusela on GitHub", app_core::open::PROJECT_PAGE),
    ("about-changes", "What's new", app_core::open::CHANGES_PAGE),
    ("about-privacy", "Privacy Policy", app_core::open::PRIVACY_PAGE),
    ("about-terms", "Terms of Use", app_core::open::TERMS_PAGE),
    ("about-problem", "Report a problem", app_core::open::PROBLEM_PAGE),
];
const CLEAR_CACHE_ID: &str = "clear-cache";
const CLEAR_HISTORY_ID: &str = "clear-history";
const RESET_ID: &str = "reset-settings";
/// The sleep timer's choices are this and their place in `app_core::sleep::CHOICES`.
const SLEEP_PREFIX: &str = "sleep-";
/// The lyrics on the desktop go while the music is paused.
const LYRICS_HIDE_PAUSED_ID: &str = "lyrics-hide-paused";
/// Move and resize the lyrics on the desktop.
const LYRICS_ARRANGE_ID: &str = "lyrics-arrange";
/// "15 more minutes", while minutes run.
const SLEEP_MORE_ID: &str = "sleep-more";
/// The lyrics size choices: (id, label, size).
const LYRICS_SIZES: [(&str, &str, LyricsSize); 4] = [
    ("lyrics-small", "Small", LyricsSize::Small),
    ("lyrics-medium", "Medium", LyricsSize::Medium),
    ("lyrics-large", "Large", LyricsSize::Large),
    ("lyrics-extra-large", "Extra large", LyricsSize::ExtraLarge),
];
/// The lyrics side choices: (id, label, side).
const LYRICS_SIDES: [(&str, &str, LyricsSide); 3] = [
    ("lyrics-left", "On the left", LyricsSide::Left),
    ("lyrics-middle", "In the middle", LyricsSide::Middle),
    ("lyrics-right", "On the right", LyricsSide::Right),
];
/// The lyrics line count choices: (id, label, lines).
const LYRICS_LINES: [(&str, &str, LyricsLines); 3] = [
    ("lyrics-lines-1", "Only the line being sung", LyricsLines::One),
    ("lyrics-lines-2", "Two lines", LyricsLines::Two),
    ("lyrics-lines-3", "Three lines", LyricsLines::Three),
];

/// What the big screen's settings panel tells the page when anything in it
/// changed: the whole list again.
const SETTINGS_EVENT: &str = "settings-menu";
/// The tray icon was clicked: the big screen opens its settings.
const SETTINGS_OPEN_EVENT: &str = "settings-open";
/// Set when the tray icon asks for the settings and cleared when the big
/// screen shows them, so a big screen that is still opening shows them too.
static SETTINGS_WANTED: AtomicBool = AtomicBool::new(false);

/// One line of the settings, as the big screen's panel shows it.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Entry {
    /// Words only: what is followed, the TV link's address.
    Text { label: String },
    /// Something to do: Cast, Clear, Quit, a page to open.
    Action { id: String, label: String, enabled: bool },
    /// A switch, or one choice of several.
    Check { id: String, label: String, enabled: bool, checked: bool },
    /// A heading over the lines that belong to it.
    Group { label: String, enabled: bool, items: Vec<Entry> },
    /// A gap between lines that go together.
    Gap,
}

fn text(label: impl Into<String>) -> Entry {
    Entry::Text { label: label.into() }
}

fn action(id: impl Into<String>, label: impl Into<String>, enabled: bool) -> Entry {
    Entry::Action { id: id.into(), label: label.into(), enabled }
}

fn check(id: impl Into<String>, label: impl Into<String>, enabled: bool, checked: bool) -> Entry {
    Entry::Check { id: id.into(), label: label.into(), enabled, checked }
}

fn group(label: impl Into<String>, enabled: bool, items: Vec<Entry>) -> Entry {
    Entry::Group { label: label.into(), enabled, items }
}

/// Adds the tray icon: a button by the clock that opens the settings on the
/// big screen. The tooltip is the product name from config. Needs
/// `MediaState` and `SettingsState` to be managed already.
pub fn install(app: &App) -> tauri::Result<()> {
    let mut tray = TrayIconBuilder::with_id(TRAY_ID).on_tray_icon_event(|tray, event| {
        // Either button: it is the one way in, and a right-click is what
        // people try first by the clock.
        if let TrayIconEvent::Click { button_state: MouseButtonState::Up, .. } = event {
            open_settings(tray.app_handle());
        }
    });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    if let Some(name) = &app.config().product_name {
        tray = tray.tooltip(name);
    }
    tray.build(app)?;
    Ok(())
}

/// Opens the big screen (over this monitor when there is only one) with its
/// settings showing.
pub fn open_settings(app: &AppHandle) {
    SETTINGS_WANTED.store(true, Ordering::SeqCst);
    stage::bring_up(app);
    let _ = app.emit(SETTINGS_OPEN_EVENT, ());
}

/// The settings, for the big screen's panel. Asking for them counts as
/// showing them.
#[tauri::command(async)]
pub fn settings_menu(app: AppHandle) -> Vec<Entry> {
    SETTINGS_WANTED.store(false, Ordering::SeqCst);
    menu(&app)
}

/// Whether the tray icon asked for the settings before the big screen was
/// there to hear it.
#[tauri::command]
pub fn settings_wanted() -> bool {
    SETTINGS_WANTED.load(Ordering::SeqCst)
}

/// A line of the settings was clicked on the big screen.
#[tauri::command(async)]
pub fn settings_choose(app: AppHandle, id: String) {
    // As the tray menu's clicks were: on the main thread.
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || choose(&handle, &id));
}

/// Does what the line `id` of the settings says.
pub fn choose(app: &AppHandle, id: &str) {
    if id == QUIT_ID {
        app.exit(0);
    } else if id == AUTOMATIC_ID {
        choose_source(app, None);
    } else if let Some(source) = id.strip_prefix(SOURCE_PREFIX) {
        choose_source(app, Some(source.to_string()));
    } else if id == LIGHT_ID {
        change_settings(app, |s| s.light_on = !s.light_on);
    } else if id == CALM_AUTO_ID {
        change_settings(app, |s| s.calm = CalmMode::Auto);
    } else if id == CALM_ALWAYS_ID {
        change_settings(app, |s| s.calm = CalmMode::Always);
    } else if id == SPARKS_ID {
        change_settings(app, |s| s.light_sparks = !s.light_sparks);
    } else if id == CALM_NEVER_ID {
        change_settings(app, |s| s.calm = CalmMode::Never);
    } else if id == STEP_ASIDE_ID {
        change_settings(app, |s| s.hide_for_fullscreen = !s.hide_for_fullscreen);
    } else if id == COVER_ICON_ID {
        change_settings(app, |s| s.icon_on = !s.icon_on);
    } else if id == PLAYER_ID {
        change_settings(app, |s| s.player_on = !s.player_on);
    } else if id == WALLPAPER_ID {
        change_settings(app, |s| s.wallpaper_on = !s.wallpaper_on);
    } else if id == COMPANION_ID {
        change_settings(app, |s| s.companion_on = !s.companion_on);
    } else if id == POOL_SIGN_IN_ID {
        crate::pool::sign_in(app);
    } else if id == POOL_SIGN_OUT_ID {
        let app = app.clone();
        std::thread::spawn(move || crate::pool::sign_out(&app));
    } else if id == stage::FILL_ID || id == stage::WINDOW_ID {
        stage::flip(app, id);
    } else if id == SOUND_ID {
        let _ = app.emit(crate::sound::OPEN_EVENT, ());
    } else if id == CAST_ID {
        crate::cast::start(app);
    } else if id == TV_LINK_ID {
        change_settings(app, |s| s.tv_link = !s.tv_link);
    } else if id == CLEAR_CACHE_ID {
        crate::cache::clear();
    } else if let Some((_, _, page)) = ABOUT_PAGES.iter().find(|(about, _, _)| *about == id) {
        if let Err(error) = app_core::open::open(page) {
            eprintln!("could not open {page}: {error}");
        }
    } else if let Some((_, _, size)) = LYRICS_SIZES.iter().find(|(choice, _, _)| *choice == id) {
        change_settings(app, |s| s.lyrics_size = *size);
        crate::lyrics::tell_look(app);
    } else if let Some((_, _, side)) = LYRICS_SIDES.iter().find(|(choice, _, _)| *choice == id) {
        change_settings(app, |s| s.lyrics_side = *side);
        crate::lyrics::tell_look(app);
    } else if let Some((_, _, lines)) = LYRICS_LINES.iter().find(|(choice, _, _)| *choice == id) {
        change_settings(app, |s| s.lyrics_lines = *lines);
        crate::lyrics::tell_look(app);
    } else if id == CLEAR_HISTORY_ID {
        let app = app.clone();
        std::thread::spawn(move || crate::search::clear_history(&app));
    } else if id == LYRICS_ARRANGE_ID {
        crate::overlays::arrange_lyrics(app, true);
    } else if id == LYRICS_HIDE_PAUSED_ID {
        change_settings(app, |s| s.lyrics_hide_paused = !s.lyrics_hide_paused);
        crate::lyrics::tell_look(app);
    } else if id == SLEEP_MORE_ID {
        let app = app.clone();
        std::thread::spawn(move || crate::sleep::more(&app));
    } else if let Some(choice) =
        id.strip_prefix(SLEEP_PREFIX).and_then(|at| at.parse::<usize>().ok()).and_then(|at| CHOICES.get(at))
    {
        let (app, choice) = (app.clone(), *choice);
        std::thread::spawn(move || crate::sleep::set(&app, choice));
    } else if id == RESET_ID {
        reset_settings(app);
    } else if id == SAFE_ID {
        change_settings(app, |s| s.safe_mode = !s.safe_mode);
        // The desktop lyrics' emojis, with grown-up words left out or not.
        crate::lyrics::tell_look(app);
        // Continue Playing's names, masked or not.
        let app = app.clone();
        std::thread::spawn(move || crate::search::tell_history(&app));
    } else if id == DEEPER_ID {
        change_settings(app, |s| s.lyrics_deeper = !s.lyrics_deeper);
    } else if id == SYNC_ID {
        change_settings(app, |s| s.lyrics_sync = !s.lyrics_sync);
    } else if id == STARTUP_ID {
        welcome::set_start_with_windows(!welcome::starts_with_windows());
        refresh(app);
    } else if id == LYRICS_ID {
        change_settings(app, |s| s.lyrics_on = !s.lyrics_on);
    } else if let Some(display) = id.strip_prefix(LYRICS_DISPLAY_PREFIX) {
        change_settings(app, |s| s.lyrics_display = Some(display.to_string()));
    }
}

/// Tells the big screen's settings what they say now. Safe to call from any thread.
pub fn refresh(app: &AppHandle) {
    let handle = app.clone();
    // Built off the caller's thread: it locks the state the caller may hold.
    std::thread::spawn(move || {
        let _ = handle.emit(SETTINGS_EVENT, menu(&handle));
    });
}

/// What the settings show for each session; a change here means they must be told again.
pub fn session_labels(state: &State) -> Vec<(String, String)> {
    state
        .sessions()
        .iter()
        .map(|s| (s.id.clone(), session_label(s)))
        .collect()
}

/// Puts the settings back as they were at install (but for Safe mode and the
/// welcome): following Automatic again, and the desktop lyrics told.
fn reset_settings(app: &AppHandle) {
    if let Ok(mut state) = app.state::<MediaState>().0.lock() {
        state.set_user_choice(None, now_ms(app));
    }
    change_settings(app, |s| *s = s.reset());
    crate::lyrics::tell_look(app);
    // The equaliser goes off, and Equalizer APO is told.
    crate::sound::changed(app);
    crate::sound::tell(app);
}

/// The user picked a source (`None` is Automatic).
pub(crate) fn choose_source(app: &AppHandle, choice: Option<String>) {
    if let Ok(mut state) = app.state::<MediaState>().0.lock() {
        state.set_user_choice(choice.clone(), now_ms(app));
    }
    change_settings(app, |s| s.followed_source = choice);
}

/// Applies a change to the settings, saves them, and brings the lights, the
/// settings panel and the listening in line. That happens even if saving fails.
pub(crate) fn change_settings(app: &AppHandle, change: impl FnOnce(&mut Settings)) {
    let snapshot = app.state::<SettingsState>().0.lock().ok().map(|mut current| {
        change(&mut current);
        current.clone()
    });
    if let (Some(snapshot), Ok(dir)) = (snapshot, app.path().app_config_dir()) {
        if let Err(error) = settings::save(&dir.join("settings.json"), &snapshot) {
            eprintln!("could not save settings: {error}");
        }
    }
    overlays::sync(app);
    crate::link::sync(app);
    refresh(app);
    // What is listened to depends on the settings and the chosen source; that
    // is brought in line on the follow thread, since it waits on the audio thread.
    if let Ok(waker) = app.state::<Waker>().0.lock() {
        let _ = waker.send(Wake::Look);
    }
}

/// Every setting, in the order the panel shows them.
fn menu(app: &AppHandle) -> Vec<Entry> {
    let (following, listen_to) = {
        let media = app.state::<MediaState>();
        let state = media.0.lock().unwrap_or_else(|e| e.into_inner());
        (text(following_text(&state)), listen_menu(&state))
    };
    let settings = app.state::<SettingsState>().0.lock().map(|s| s.clone()).unwrap_or_default();
    let displays = overlays::connected_displays(app);

    let stage_items = stage::tray_items(&settings, displays.len());
    // Or the TV's own browser shows it, at the TV's own resolution. Plain
    // HTTP on the home network for now, so it says so before it is switched on.
    let tv_lines = match crate::link::status() {
        crate::link::Status::On { by_name: Some(name), by_number } => vec![
            format!("On the TV, open {name}"),
            format!("Or, without the music video: {by_number}"),
            TV_LINK_WARNING.to_string(),
        ],
        crate::link::Status::On { by_name: None, by_number } => {
            vec![format!("On the TV, open {by_number}"), TV_LINK_WARNING.to_string()]
        }
        crate::link::Status::Failed(why) => vec![format!("Could not start: {why}")],
        crate::link::Status::Off => Vec::new(),
    };
    let mut screens: Vec<Entry> = stage_items.into_iter().map(|(id, label, ticked)| check(id, label, true, ticked)).collect();
    screens.extend([
        // Opens Windows' list of TVs nearby; the big screen goes to the one picked.
        action(CAST_ID, "Cast big screen to a TV...", true),
        check(TV_LINK_ID, TV_LINK_LABEL, true, settings.tv_link),
    ]);
    screens.extend(tv_lines.into_iter().map(text));

    let mut items = vec![following, listen_to, light_menu(&settings), lyrics_menu(app, &settings, &displays)];
    #[cfg(target_os = "macos")]
    if app_core::mac::refused() {
        items.insert(1, text("macOS does not let iMusela see the player: allow it in System Settings, Privacy & Security, Automation"));
    }
    items.push(lyrics_size_menu(&settings));
    // Takes effect from the next song.
    items.push(check(DEEPER_ID, "Deeper lyrics search", settings.lyrics_on || settings.stage_on, settings.lyrics_deeper));
    items.push(check(SYNC_ID, "Keep lyrics in step", settings.lyrics_on || settings.stage_on, settings.lyrics_sync));
    items.push(group("Big screen", true, screens));
    // The equaliser and effects, through Equalizer APO.
    #[cfg(windows)]
    items.push(action(SOUND_ID, "Sound...", true));
    items.extend([
        check(PLAYER_ID, "Player on the desktop", true, settings.player_on),
        check(WALLPAPER_ID, "Moving wallpaper", true, settings.wallpaper_on),
        check(COVER_ICON_ID, "Cover as icon", true, settings.icon_on),
        // Needs the browser extension; off until asked for.
        check(COMPANION_ID, "Music sites in the browser", true, settings.companion_on),
    ]);
    if let Some(pool) = pool_menu(app) {
        items.push(pool);
    }
    items.extend([
        // The light, the lyrics and the player all step aside.
        check(
            STEP_ASIDE_ID,
            "Step aside for full screen",
            settings.light_on || settings.lyrics_on || settings.player_on || settings.wallpaper_on,
            settings.hide_for_fullscreen,
        ),
        // For children: swearing masked, no music videos, no explicit songs in search.
        check(SAFE_ID, "Safe mode for kids", true, settings.safe_mode),
        sleep_menu(app),
        about_menu(app),
        Entry::Gap,
        // Read from the registry each time, so a change made elsewhere shows.
        check(STARTUP_ID, STARTUP_LABEL, true, welcome::starts_with_windows()),
        action(CLEAR_CACHE_ID, "Clear saved lyrics and covers", true),
        action(CLEAR_HISTORY_ID, "Clear Continue Playing", true),
        // In a group of its own, so one stray click does not undo every choice.
        group("Reset all settings", true, vec![action(RESET_ID, "Reset every setting to how it was at install", true)]),
        action(QUIT_ID, "Quit", true),
    ]);
    items
}

/// The pool site, when the app was built with its address: who is signed
/// in, and the way in or out.
fn pool_menu(app: &AppHandle) -> Option<Entry> {
    crate::pool::site()?;
    let items = match crate::pool::status(app) {
        crate::pool::Status::SignedIn(name) => vec![
            text(match name {
                Some(name) => format!("Signed in as {name}"),
                None => "Signed in".to_string(),
            }),
            text("Songs played in iMusela use its videos"),
            action(POOL_SIGN_OUT_ID, "Sign out", true),
        ],
        _ => vec![text("Not signed in"), action(POOL_SIGN_IN_ID, "Sign in...", true)],
    };
    Some(group("Music pool", true, items))
}

/// How big the lyrics on the desktop are, which side they sit on, and how many lines they show.
fn lyrics_size_menu(settings: &Settings) -> Entry {
    let mut items: Vec<Entry> =
        LYRICS_SIZES.iter().map(|(id, label, size)| check(*id, *label, true, settings.lyrics_size == *size)).collect();
    items.push(Entry::Gap);
    items.extend(LYRICS_SIDES.iter().map(|(id, label, side)| check(*id, *label, true, settings.lyrics_side == *side)));
    items.push(Entry::Gap);
    items.extend(LYRICS_LINES.iter().map(|(id, label, lines)| check(*id, *label, true, settings.lyrics_lines == *lines)));
    items.push(Entry::Gap);
    items.push(check(LYRICS_HIDE_PAUSED_ID, "Hide while paused", true, settings.lyrics_hide_paused));
    items.push(Entry::Gap);
    // The big screen has the lyrics itself while it shows, and its own arranging.
    items.push(action(LYRICS_ARRANGE_ID, "Arrange the lyrics", !crate::overlays::stage_showing()));
    group("Lyrics size, side and lines", settings.lyrics_on, items)
}

/// The sleep timer: off, a number of minutes, or the end of the song. Its
/// name says what it is set to.
fn sleep_menu(app: &AppHandle) -> Entry {
    let chosen = crate::sleep::choice(app);
    let mut items: Vec<Entry> = CHOICES
        .iter()
        .enumerate()
        .map(|(at, choice)| check(format!("{SLEEP_PREFIX}{at}"), choice.label(), true, *choice == chosen))
        .collect();
    // While minutes run, they can be pushed back.
    if matches!(chosen, SleepChoice::Minutes(_)) {
        items.push(Entry::Gap);
        items.push(action(SLEEP_MORE_ID, "15 more minutes", true));
    }
    let title = match chosen {
        SleepChoice::Off => "Sleep timer".to_string(),
        SleepChoice::EndOfSong => "Sleep timer: end of this song".to_string(),
        choice => format!("Sleep timer: {}", choice.label()),
    };
    group(title, true, items)
}

/// The app's version, and its pages on GitHub.
fn about_menu(app: &AppHandle) -> Entry {
    let mut items = vec![text(format!("iMusela {}", app.package_info().version))];
    items.extend(ABOUT_PAGES.iter().map(|(id, label, _)| action(*id, *label, true)));
    group("About iMusela", true, items)
}

/// With one screen the lyrics need only a switch; with several, also a choice of screen.
fn lyrics_menu(app: &AppHandle, settings: &Settings, displays: &[Display]) -> Entry {
    if displays.len() < 2 {
        return check(LYRICS_ID, "Lyrics", true, settings.lyrics_on);
    }
    // The tick is on the screen the lyrics would be on right now.
    let main = app.primary_monitor().ok().flatten().and_then(|monitor| overlays::monitor_id(&monitor));
    let always = Settings { lyrics_on: true, ..settings.clone() };
    let current = lyrics_display(displays, &always, main.as_deref(), true, true).map(|d| d.id);
    let mut items = vec![check(LYRICS_ID, "On", true, settings.lyrics_on), Entry::Gap];
    items.extend(displays.iter().enumerate().map(|(index, display)| {
        check(
            format!("{LYRICS_DISPLAY_PREFIX}{}", display.id),
            format!("Screen {} ({} x {})", index + 1, display.width, display.height),
            settings.lyrics_on,
            current.as_deref() == Some(display.id.as_str()),
        )
    }));
    group("Lyrics", true, items)
}

fn listen_menu(state: &State) -> Entry {
    let choice = state.user_choice();
    let mut items = vec![check(AUTOMATIC_ID, "Automatic", true, choice.is_none())];
    for session in state.sessions() {
        let chosen = choice == Some(session.id.as_str());
        items.push(check(source_id(&session.id), session_label(session), true, chosen));
    }
    // A chosen source that is not running stays visible, so the list never
    // looks like nothing is selected.
    if let Some(id) = choice.filter(|id| !state.sessions().iter().any(|s| s.id == *id)) {
        let label = format!("{} (not running)", app_name(&source_app_from_id(id)));
        items.push(check(source_id(id), label, false, true));
    }
    group("Listen to", true, items)
}

/// The light is drawn around the big screen only, so it has no screens to choose.
fn light_menu(settings: &Settings) -> Entry {
    let calm = |id: &str, label: &str, mode: CalmMode| check(id, label, settings.light_on, settings.calm == mode);
    group(
        "Light",
        true,
        vec![
            check(LIGHT_ID, "On", true, settings.light_on),
            check(SPARKS_ID, "Sparks", settings.light_on, settings.light_sparks),
            Entry::Gap,
            text("Calm mode"),
            calm(CALM_AUTO_ID, "On battery or in Energy Saver", CalmMode::Auto),
            calm(CALM_ALWAYS_ID, "Always", CalmMode::Always),
            calm(CALM_NEVER_ID, "Never", CalmMode::Never),
        ],
    )
}

fn source_id(session_id: &str) -> String {
    format!("{SOURCE_PREFIX}{session_id}")
}

fn following_text(state: &State) -> String {
    match state.followed() {
        Some(session) => format!("Following: {}", session_label(session)),
        None => "Not playing".to_string(),
    }
}

pub(crate) fn session_label(session: &Session) -> String {
    let name = app_name(&session.app);
    match session.track.as_ref().map(|t| t.title.as_str()) {
        Some(title) if !title.is_empty() => format!("{name} - {title}"),
        _ => name,
    }
}

pub(crate) fn app_name(app: &SourceApp) -> String {
    match app {
        SourceApp::AppleMusic => "Apple Music".to_string(),
        SourceApp::Spotify => "Spotify".to_string(),
        SourceApp::Browser(name) | SourceApp::Other(name) => name.clone(),
    }
}
