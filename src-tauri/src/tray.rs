use app_core::{
    displays::{lyrics_display, Display},
    media::{source_app_from_id, Session, SourceApp},
    settings::{self, CalmMode, LyricsLines, LyricsSide, LyricsSize, Settings},
    state::State,
};
use app_core::sleep::{SleepChoice, CHOICES};
use tauri::{
    menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::TrayIconBuilder,
    App, AppHandle, Manager, Wry,
};

use crate::{now_ms, overlays, stage, welcome, MediaState, SettingsState, Wake, Waker};

pub const TRAY_ID: &str = "main";
const QUIT_ID: &str = "quit";
const AUTOMATIC_ID: &str = "auto";
const SOURCE_PREFIX: &str = "src:";
const LIGHT_ID: &str = "light";
const CALM_AUTO_ID: &str = "calm:auto";
const CALM_ALWAYS_ID: &str = "calm:always";
const CALM_NEVER_ID: &str = "calm:never";
const STEP_ASIDE_ID: &str = "step-aside";
const COVER_ICON_ID: &str = "cover-icon";
const LYRICS_ID: &str = "lyrics";
const LYRICS_DISPLAY_PREFIX: &str = "lyr:";
const PLAYER_ID: &str = "player";
const COMPANION_ID: &str = "companion";
const WALLPAPER_ID: &str = "wallpaper";
const STARTUP_ID: &str = "startup";
const STAGE_ID: &str = "stage";
const CAST_ID: &str = "cast";
const TV_LINK_ID: &str = "tv-link";
const TV_LINK_LABEL: &str = "Big screen in a TV's browser (not encrypted)";
/// The TV link is not encrypted yet: what that means, shown while it is on.
const TV_LINK_WARNING: &str = "    Not encrypted: others on your Wi-Fi could see what plays";
const DEEPER_ID: &str = "lyrics-deeper";
const SAFE_ID: &str = "safe-mode";
/// The About menu's pages, each opened in the browser: (id, label, page).
const ABOUT_PAGES: [(&str, &str, &str); 7] = [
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

/// Adds the tray icon with the source chooser, the light, lyrics and icon switches and Quit.
/// The tooltip is the product name from config. Needs `MediaState` and
/// `SettingsState` to be managed already.
pub fn install(app: &App) -> tauri::Result<()> {
    let menu = build_menu(app.handle())?;

    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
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
            } else if id == STAGE_ID {
                stage::flip(app);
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
                // Continue Playing's names, masked or not.
                let app = app.clone();
                std::thread::spawn(move || crate::search::tell_history(&app));
            } else if id == DEEPER_ID {
                change_settings(app, |s| s.lyrics_deeper = !s.lyrics_deeper);
            } else if id == STARTUP_ID {
                welcome::set_start_with_windows(!welcome::starts_with_windows());
                refresh(app);
            } else if id == LYRICS_ID {
                change_settings(app, |s| s.lyrics_on = !s.lyrics_on);
            } else if let Some(display) = id.strip_prefix(LYRICS_DISPLAY_PREFIX) {
                change_settings(app, |s| s.lyrics_display = Some(display.to_string()));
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

/// Rebuilds the tray menu from the current state. Safe to call from any thread.
pub fn refresh(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(tray) = handle.tray_by_id(TRAY_ID) else {
            return;
        };
        if let Ok(menu) = build_menu(&handle) {
            let _ = tray.set_menu(Some(menu));
        }
    });
}

/// What the menu shows for each session; a change here means the menu must be rebuilt.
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
}

/// The user picked a source (`None` is Automatic).
pub(crate) fn choose_source(app: &AppHandle, choice: Option<String>) {
    if let Ok(mut state) = app.state::<MediaState>().0.lock() {
        state.set_user_choice(choice.clone(), now_ms(app));
    }
    change_settings(app, |s| s.followed_source = choice);
}

/// Applies a change to the settings, saves them, and brings the lights, the
/// menu and the listening in line. That happens even if saving fails.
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

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let (following, listen_to) = {
        let media = app.state::<MediaState>();
        let state = media.0.lock().unwrap_or_else(|e| e.into_inner());
        let following = MenuItem::new(app, following_text(&state), false, None::<&str>)?;
        (following, listen_menu(app, &state)?)
    };
    let settings = app
        .state::<SettingsState>()
        .0
        .lock()
        .map(|s| s.clone())
        .unwrap_or_default();
    let displays = overlays::connected_displays(app);
    let light = light_menu(app, &settings)?;
    let lyrics = lyrics_menu(app, &settings, &displays)?;
    let lyrics: &dyn IsMenuItem<Wry> = match &lyrics {
        LyricsMenu::Switch(item) => item,
        LyricsMenu::WithScreens(menu) => menu,
    };

    let cover_icon = CheckMenuItem::with_id(
        app,
        COVER_ICON_ID,
        "Cover as icon",
        true,
        settings.icon_on,
        None::<&str>,
    )?;

    let (stage_label, stage_ticked) = stage::tray_item(&settings, displays.len());
    let big_screen = CheckMenuItem::with_id(app, STAGE_ID, stage_label, true, stage_ticked, None::<&str>)?;
    // Opens Windows' list of TVs nearby; the big screen goes to the one picked.
    let cast = MenuItem::with_id(app, CAST_ID, "Cast big screen to a TV...", true, None::<&str>)?;
    // Or the TV's own browser shows it, at the TV's own resolution. Plain
    // HTTP on the home network for now, so it says so before it is switched on.
    let tv_link = CheckMenuItem::with_id(app, TV_LINK_ID, TV_LINK_LABEL, true, settings.tv_link, None::<&str>)?;
    let tv_lines = match crate::link::status() {
        crate::link::Status::On { by_name: Some(name), by_number } => vec![
            format!("    On the TV, open {name}"),
            format!("    Or, without the music video: {by_number}"),
            TV_LINK_WARNING.to_string(),
        ],
        crate::link::Status::On { by_name: None, by_number } => {
            vec![format!("    On the TV, open {by_number}"), TV_LINK_WARNING.to_string()]
        }
        crate::link::Status::Failed(why) => vec![format!("    Could not start: {why}")],
        crate::link::Status::Off => Vec::new(),
    };
    let tv_lines = tv_lines
        .into_iter()
        .map(|text| MenuItem::new(app, text, false, None::<&str>))
        .collect::<tauri::Result<Vec<_>>>()?;

    // Takes effect from the next song.
    let deeper = CheckMenuItem::with_id(
        app,
        DEEPER_ID,
        "Deeper lyrics search",
        settings.lyrics_on || settings.stage_on,
        settings.lyrics_deeper,
        None::<&str>,
    )?;

    let player = CheckMenuItem::with_id(
        app,
        PLAYER_ID,
        "Player on the desktop",
        true,
        settings.player_on,
        None::<&str>,
    )?;

    let wallpaper = CheckMenuItem::with_id(
        app,
        WALLPAPER_ID,
        "Moving wallpaper",
        true,
        settings.wallpaper_on,
        None::<&str>,
    )?;

    // Needs the browser extension; off until asked for.
    let companion = CheckMenuItem::with_id(
        app,
        COMPANION_ID,
        "Music sites in the browser",
        true,
        settings.companion_on,
        None::<&str>,
    )?;

    // The light, the lyrics and the player all step aside.
    let step_aside = CheckMenuItem::with_id(
        app,
        STEP_ASIDE_ID,
        "Step aside for full screen",
        settings.light_on || settings.lyrics_on || settings.player_on || settings.wallpaper_on,
        settings.hide_for_fullscreen,
        None::<&str>,
    )?;

    // Read from the registry each time, so a change made elsewhere shows.
    let startup = CheckMenuItem::with_id(
        app,
        STARTUP_ID,
        "Start with Windows",
        true,
        welcome::starts_with_windows(),
        None::<&str>,
    )?;

    // For children: swearing masked, no music videos, no explicit songs in search.
    let safe = CheckMenuItem::with_id(app, SAFE_ID, "Safe mode for kids", true, settings.safe_mode, None::<&str>)?;
    let lyrics_size = lyrics_size_menu(app, &settings)?;
    let about = about_menu(app)?;
    let sleep = sleep_menu(app)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let clear_cache =
        MenuItem::with_id(app, CLEAR_CACHE_ID, "Clear saved lyrics and covers", true, None::<&str>)?;
    let clear_history = MenuItem::with_id(app, CLEAR_HISTORY_ID, "Clear Continue Playing", true, None::<&str>)?;
    // In a submenu of its own, so one stray click does not undo every choice.
    let reset_item =
        MenuItem::with_id(app, RESET_ID, "Reset every setting to how it was at install", true, None::<&str>)?;
    let reset = Submenu::with_items(app, "Reset all settings", true, &[&reset_item])?;
    let quit = MenuItem::with_id(app, QUIT_ID, "Quit", true, None::<&str>)?;
    let mut items: Vec<&dyn IsMenuItem<Wry>> =
        vec![&following, &listen_to, &light, lyrics, &lyrics_size, &deeper, &big_screen, &cast, &tv_link];
    items.extend(tv_lines.iter().map(|line| line as &dyn IsMenuItem<Wry>));
    items.extend([
        &player as &dyn IsMenuItem<Wry>, &wallpaper, &cover_icon, &companion, &step_aside, &safe, &sleep, &about, &separator, &startup,
        &clear_cache, &clear_history, &reset, &quit,
    ]);
    Menu::with_items(app, &items)
}

/// How big the lyrics on the desktop are, which side they sit on, and how many lines they show.
fn lyrics_size_menu(app: &AppHandle, settings: &Settings) -> tauri::Result<Submenu<Wry>> {
    let sizes = LYRICS_SIZES
        .iter()
        .map(|(id, label, size)| CheckMenuItem::with_id(app, *id, *label, true, settings.lyrics_size == *size, None::<&str>))
        .collect::<tauri::Result<Vec<_>>>()?;
    let sides = LYRICS_SIDES
        .iter()
        .map(|(id, label, side)| CheckMenuItem::with_id(app, *id, *label, true, settings.lyrics_side == *side, None::<&str>))
        .collect::<tauri::Result<Vec<_>>>()?;
    let counts = LYRICS_LINES
        .iter()
        .map(|(id, label, lines)| CheckMenuItem::with_id(app, *id, *label, true, settings.lyrics_lines == *lines, None::<&str>))
        .collect::<tauri::Result<Vec<_>>>()?;
    let separator = PredefinedMenuItem::separator(app)?;
    let separator_too = PredefinedMenuItem::separator(app)?;
    let mut items: Vec<&dyn IsMenuItem<Wry>> = sizes.iter().map(|choice| choice as _).collect();
    items.push(&separator);
    items.extend(sides.iter().map(|choice| choice as &dyn IsMenuItem<Wry>));
    items.push(&separator_too);
    items.extend(counts.iter().map(|choice| choice as &dyn IsMenuItem<Wry>));
    let separator_last = PredefinedMenuItem::separator(app)?;
    let hide_paused = CheckMenuItem::with_id(
        app,
        LYRICS_HIDE_PAUSED_ID,
        "Hide while paused",
        true,
        settings.lyrics_hide_paused,
        None::<&str>,
    )?;
    items.push(&separator_last);
    items.push(&hide_paused);
    Submenu::with_items(app, "Lyrics size, side and lines", settings.lyrics_on, &items)
}

/// The app's version, and its pages on GitHub.
/// The sleep timer: off, a number of minutes, or the end of the song. Its
/// name says what it is set to.
fn sleep_menu(app: &AppHandle) -> tauri::Result<Submenu<Wry>> {
    let chosen = crate::sleep::choice(app);
    let choices = CHOICES
        .iter()
        .enumerate()
        .map(|(at, choice)| {
            CheckMenuItem::with_id(app, format!("{SLEEP_PREFIX}{at}"), choice.label(), true, *choice == chosen, None::<&str>)
        })
        .collect::<tauri::Result<Vec<_>>>()?;
    let mut items: Vec<&dyn IsMenuItem<Wry>> = choices.iter().map(|item| item as &dyn IsMenuItem<Wry>).collect();
    // While minutes run, they can be pushed back.
    let separator = PredefinedMenuItem::separator(app)?;
    let more = MenuItem::with_id(app, SLEEP_MORE_ID, "15 more minutes", true, None::<&str>)?;
    if matches!(chosen, SleepChoice::Minutes(_)) {
        items.push(&separator);
        items.push(&more);
    }
    let title = match chosen {
        SleepChoice::Off => "Sleep timer".to_string(),
        SleepChoice::EndOfSong => "Sleep timer: end of this song".to_string(),
        choice => format!("Sleep timer: {}", choice.label()),
    };
    Submenu::with_items(app, title, true, &items)
}

fn about_menu(app: &AppHandle) -> tauri::Result<Submenu<Wry>> {
    let version = MenuItem::new(app, format!("iMusela {}", app.package_info().version), false, None::<&str>)?;
    let pages = ABOUT_PAGES
        .iter()
        .map(|(id, label, _)| MenuItem::with_id(app, *id, *label, true, None::<&str>))
        .collect::<tauri::Result<Vec<_>>>()?;
    let mut items: Vec<&dyn IsMenuItem<Wry>> = vec![&version];
    items.extend(pages.iter().map(|page| page as &dyn IsMenuItem<Wry>));
    Submenu::with_items(app, "About iMusela", true, &items)
}

/// With one screen the lyrics need only a switch; with several, also a choice of screen.
enum LyricsMenu {
    Switch(CheckMenuItem<Wry>),
    WithScreens(Submenu<Wry>),
}

fn lyrics_menu(
    app: &AppHandle,
    settings: &Settings,
    displays: &[Display],
) -> tauri::Result<LyricsMenu> {
    let switch = |label: &str| {
        CheckMenuItem::with_id(app, LYRICS_ID, label, true, settings.lyrics_on, None::<&str>)
    };
    if displays.len() < 2 {
        return Ok(LyricsMenu::Switch(switch("Lyrics")?));
    }

    let on = switch("On")?;
    let separator = PredefinedMenuItem::separator(app)?;
    // The tick is on the screen the lyrics would be on right now.
    let main = app.primary_monitor().ok().flatten().and_then(|monitor| monitor.name().cloned());
    let always = Settings { lyrics_on: true, ..settings.clone() };
    let current = lyrics_display(displays, &always, main.as_deref(), true, true).map(|d| d.id);
    let mut screens = Vec::new();
    for (index, display) in displays.iter().enumerate() {
        screens.push(CheckMenuItem::with_id(
            app,
            format!("{LYRICS_DISPLAY_PREFIX}{}", display.id),
            format!("Screen {} ({} x {})", index + 1, display.width, display.height),
            settings.lyrics_on,
            current.as_deref() == Some(display.id.as_str()),
            None::<&str>,
        )?);
    }
    let mut items: Vec<&dyn IsMenuItem<Wry>> = vec![&on, &separator];
    items.extend(screens.iter().map(|s| s as &dyn IsMenuItem<Wry>));
    Ok(LyricsMenu::WithScreens(Submenu::with_items(app, "Lyrics", true, &items)?))
}

fn listen_menu(app: &AppHandle, state: &State) -> tauri::Result<Submenu<Wry>> {
    let check = |id: String, label: String, enabled: bool, checked: bool| {
        CheckMenuItem::with_id(app, id, label, enabled, checked, None::<&str>)
    };
    let choice = state.user_choice();
    let mut entries = vec![check(AUTOMATIC_ID.into(), "Automatic".into(), true, choice.is_none())?];
    for session in state.sessions() {
        let chosen = choice == Some(session.id.as_str());
        entries.push(check(source_id(&session.id), session_label(session), true, chosen)?);
    }
    // A chosen source that is not running stays visible, so the menu never
    // looks like nothing is selected.
    if let Some(id) = choice.filter(|id| !state.sessions().iter().any(|s| s.id == *id)) {
        let label = format!("{} (not running)", app_name(&source_app_from_id(id)));
        entries.push(check(source_id(id), label, false, true)?);
    }
    let items: Vec<&dyn IsMenuItem<Wry>> = entries.iter().map(|e| e as _).collect();
    Submenu::with_items(app, "Listen to", true, &items)
}

/// The light is drawn around the big screen only, so it has no screens to choose.
fn light_menu(app: &AppHandle, settings: &Settings) -> tauri::Result<Submenu<Wry>> {
    let on = CheckMenuItem::with_id(app, LIGHT_ID, "On", true, settings.light_on, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let calm = |id: &str, label: &str, mode: CalmMode| {
        CheckMenuItem::with_id(app, id, label, true, settings.calm == mode, None::<&str>)
    };
    let calm_modes = [
        calm(CALM_AUTO_ID, "On battery or in Energy Saver", CalmMode::Auto)?,
        calm(CALM_ALWAYS_ID, "Always", CalmMode::Always)?,
        calm(CALM_NEVER_ID, "Never", CalmMode::Never)?,
    ];
    let calm_items: Vec<&dyn IsMenuItem<Wry>> = calm_modes.iter().map(|m| m as _).collect();
    let calm_menu = Submenu::with_items(app, "Calm mode", settings.light_on, &calm_items)?;
    Submenu::with_items(app, "Light", true, &[&on as &dyn IsMenuItem<Wry>, &separator, &calm_menu])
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
