//! The desktop player: tells its page about the song, where it is, the
//! artist's albums, the switches and the sources, and passes on what the page
//! asks for. The names and shapes must match `src/lib/events.ts`.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use app_core::{
    catalog::{arrange, bigger_cover, itunes::Itunes, lead_artist, Album, Catalog},
    lyrics::clock::PlayClock,
    media::{Command, Session, SourceApp},
    once::{AskOnce, Want},
    picture::data_url,
    player::Shape,
    power::is_calm,
    settings::{CalmMode, Settings},
    state::State,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::{lyrics::wall_ms, now_ms, overlays, power_facts, tray, MediaState, SettingsState, Wake, Waker};

const SONG_EVENT: &str = "player:song";
const CLOCK_EVENT: &str = "player:clock";
const ALBUMS_EVENT: &str = "player:albums";
const SETTINGS_EVENT: &str = "player:settings";
const SOURCES_EVENT: &str = "player:sources";

/// How long an artist must stay before their albums are asked for, so that
/// skipping through songs does not ask about every one of them.
const SETTLE: Duration = Duration::from_millis(400);
/// The most covers in the cover flow, and how many pixels wide each is asked for.
const MOST_COVERS: usize = 9;
/// Large enough to stay sharp on the big screen's cover flow, even close up.
const COVER_PIXELS: u32 = 1200;

type Source = Arc<dyn Catalog + Send + Sync>;

#[derive(Default)]
pub struct Player {
    now: Mutex<Now>,
    /// Made the first time albums are asked for, so an idle app holds nothing.
    catalog: OnceLock<Source>,
    /// The shape of the window, as a `Shape`. Kept apart from the lock so the
    /// main thread can read it without waiting.
    shape: AtomicU8,
    /// Whether the window is real glass right now; set where the window is made.
    glass: AtomicBool,
}

#[derive(Default)]
struct Now {
    /// What the page was last told, to tell it only of changes.
    song: Option<SongKey>,
    settings: Option<LookState>,
    sources: Option<SourcesState>,
    clock: PlayClock,
    /// The artist's albums, asked for once per artist.
    albums: AskOnce<String, Vec<Album>>,
    /// The ticket of that asking.
    ticket: u64,
    /// The asking and the album the covers were last fetched for.
    fetched_for: Option<(u64, String)>,
    /// Covers already fetched, by their address, as pictures for the page.
    /// Held in memory only, and only for the artist being played.
    covers: HashMap<String, String>,
}

/// What makes a song the same song to the page; the cover is told apart by its size.
#[derive(Clone, PartialEq)]
struct SongKey {
    title: String,
    artist: String,
    album: String,
    length_ms: Option<u64>,
    cover_bytes: usize,
    /// Whether safe mode masks its names, so switching it tells the page again.
    safe: bool,
}

#[derive(Clone, Serialize)]
pub struct SongState {
    title: String,
    artist: String,
    album: String,
    length_ms: Option<u64>,
    cover: Option<String>,
    /// Spotify's DJ talking between songs, not a song.
    dj: bool,
}

#[derive(Clone, Default, Serialize)]
pub struct ClockState {
    position_ms: u64,
    playing: bool,
}

#[derive(Clone, Serialize)]
struct AlbumState {
    title: String,
    year: Option<u16>,
    cover: String,
}

#[derive(Clone, Default, Serialize)]
pub struct AlbumsState {
    albums: Vec<AlbumState>,
    current: Option<usize>,
}

/// The switches the page shows, and whether its window is real glass.
#[derive(Clone, PartialEq, Serialize)]
pub struct LookState {
    light: bool,
    /// The light as a ragged edge with sparks, rather than a smooth glow.
    sparks: bool,
    lyrics: bool,
    icon: bool,
    fullscreen: bool,
    /// Calm chosen always (the moon on the big screen).
    calm: bool,
    glass: bool,
    /// Safe mode, for children: the big screen shows no video and no
    /// grown-up emojis.
    safe: bool,
    /// The big screen's clock counts to 24, as Windows' own does.
    hours24: bool,
    /// When the sleep timer pauses, in milliseconds since 1970; `None` unless
    /// minutes were chosen.
    sleep_until_ms: Option<u64>,
    /// The sleep timer pauses at the end of the song.
    sleep_end_of_song: bool,
    /// The sleep timer has paused the music, and it has not played since.
    sleep_done: bool,
}

#[derive(Clone, PartialEq, Serialize)]
struct SourceState {
    id: String,
    name: String,
    chosen: bool,
}

#[derive(Clone, Default, PartialEq, Serialize)]
pub struct SourcesState {
    sources: Vec<SourceState>,
    automatic: bool,
    following: String,
}

#[derive(Clone, Serialize)]
pub struct PlayerState {
    song: Option<SongState>,
    clock: ClockState,
    albums: AlbumsState,
    settings: LookState,
    sources: SourcesState,
    shape: &'static str,
    /// Whether Spotify's DJ is on, with its own button to show.
    dj: bool,
}

fn shape_from(number: u8) -> Shape {
    match number {
        1 => Shape::Bar,
        2 => Shape::Card,
        _ => Shape::Handle,
    }
}

fn shape_name(shape: Shape) -> &'static str {
    match shape {
        Shape::Handle => "handle",
        Shape::Bar => "bar",
        Shape::Card => "card",
    }
}

/// The shape the window should have.
pub fn shape(app: &AppHandle) -> Shape {
    shape_from(app.state::<Player>().shape.load(Ordering::Relaxed))
}

/// The window was closed: the next one starts at rest.
pub fn rest(app: &AppHandle) {
    app.state::<Player>().shape.store(0, Ordering::Relaxed);
}

/// Called where the window is made, when it became or stopped being real glass.
pub fn set_glass(app: &AppHandle, glass: bool) {
    if app.state::<Player>().glass.swap(glass, Ordering::Relaxed) != glass {
        // The page paints its own background when the glass is not there.
        if let Ok(waker) = app.state::<Waker>().0.lock() {
            let _ = waker.send(Wake::Look);
        }
    }
}

/// Whether the window should be glass: not in calm, where blur is left out.
pub fn wants_glass(app: &AppHandle, settings: &Settings) -> bool {
    !is_calm(&power_facts(app), settings)
}

fn song_key(session: &Session, safe: bool) -> Option<SongKey> {
    let track = session.track.as_ref()?;
    Some(SongKey {
        title: track.title.clone(),
        artist: track.artist.clone(),
        album: track.album.clone(),
        length_ms: track.duration_ms.filter(|length| *length > 0),
        cover_bytes: track.artwork.as_ref().map_or(0, Vec::len),
        safe,
    })
}

/// A name as it is shown: in safe mode, with swearing masked.
pub(crate) fn shown_name(name: &str, safe: bool) -> String {
    if safe {
        app_core::safe::masked(name)
    } else {
        name.to_string()
    }
}

fn song_state(session: &Session, safe: bool) -> Option<SongState> {
    let key = song_key(session, safe)?;
    let cover = session.track.as_ref().and_then(|track| track.artwork.as_deref());
    Some(SongState {
        title: shown_name(&key.title, safe),
        artist: shown_name(&key.artist, safe),
        album: shown_name(&key.album, safe),
        length_ms: key.length_ms,
        cover: cover.filter(|bytes| !bytes.is_empty()).map(data_url),
        dj: session.dj_talking(),
    })
}

fn settings_state(app: &AppHandle, settings: &Settings, glass: bool) -> LookState {
    let (sleep_until_ms, sleep_end_of_song, sleep_done) = crate::sleep::shown(app);
    LookState {
        light: settings.light_on,
        sparks: settings.light_sparks,
        lyrics: settings.lyrics_on,
        icon: settings.icon_on,
        fullscreen: settings.hide_for_fullscreen,
        calm: settings.calm == CalmMode::Always,
        glass,
        safe: settings.safe_mode,
        hours24: app_core::clock::uses_24_hours(),
        sleep_until_ms,
        sleep_end_of_song,
        sleep_done,
    }
}

fn sources_state(state: &State) -> SourcesState {
    let choice = state.user_choice();
    SourcesState {
        sources: state
            .sessions()
            .iter()
            .map(|session| SourceState {
                id: session.id.clone(),
                name: tray::session_label(session),
                chosen: choice == Some(session.id.as_str()),
            })
            .collect(),
        automatic: choice.is_none(),
        following: state.current().map(|session| tray::app_name(&session.app)).unwrap_or_default(),
    }
}

/// The covers for the page: the albums around `album` whose pictures are here.
fn albums_state(now: &Now, album: &str) -> AlbumsState {
    let (shown, current) = arrange(now.albums.value().clone(), album, MOST_COVERS);
    let mut state = AlbumsState::default();
    for (index, album) in shown.into_iter().enumerate() {
        if let Some(cover) = now.covers.get(&album.cover_url) {
            if current == Some(index) {
                state.current = Some(state.albums.len());
            }
            state.albums.push(AlbumState { title: album.title, year: album.year, cover: cover.clone() });
        }
    }
    state
}

/// The song the player shows, if any: the current one while the player, or
/// the big screen, is on.
fn shown_session(app: &AppHandle, settings: &Settings) -> (Option<Session>, bool, SourcesState) {
    let time = now_ms(app);
    app.state::<MediaState>()
        .0
        .lock()
        .map(|state| {
            let session = state.current().cloned().filter(|_| settings.player_on || crate::link::big_screen_anywhere());
            (session, state.is_active(time), sources_state(&state))
        })
        .unwrap_or_default()
}

/// Asked by the player page once, as it opens. Answered off the main thread,
/// which must never wait for a lock.
#[tauri::command(async)]
pub fn player_state(app: AppHandle, player: tauri::State<'_, Player>) -> PlayerState {
    let settings = app.state::<SettingsState>().0.lock().map(|s| s.clone()).unwrap_or_default();
    let (session, _, sources) = shown_session(&app, &settings);
    let now = player.now.lock().unwrap_or_else(|e| e.into_inner());
    let album = session.as_ref().and_then(|s| s.track.as_ref()).map_or("", |t| t.album.as_str());
    PlayerState {
        song: session.as_ref().and_then(|session| song_state(session, settings.safe_mode)),
        clock: ClockState {
            position_ms: now.clock.position(now_ms(&app)),
            playing: now.clock.playing(),
        },
        albums: albums_state(&now, album),
        settings: settings_state(&app, &settings, player.glass.load(Ordering::Relaxed)),
        sources,
        shape: shape_name(shape(&app)),
        dj: crate::dj::on(&app),
    }
}

/// A button of the followed player was pressed. A press that cannot be passed
/// on (the player has just closed, say) does nothing.
#[tauri::command(async)]
pub fn player_command(app: AppHandle, name: String, position_ms: Option<u64>) {
    let Some(command) = Command::named(&name, position_ms) else {
        return;
    };
    let id = app
        .state::<MediaState>()
        .0
        .lock()
        .ok()
        .and_then(|state| state.current().map(|session| session.id.clone()));
    let Some(id) = id else {
        return;
    };
    if crate::engine::is_engine(&id) {
        crate::engine::command(&app, command);
        return;
    }
    // Asking waits for the system's answer; a thread of its own keeps that
    // away from everything else.
    std::thread::spawn(move || {
        if let Err(error) = crate::companion::press(&app, &id, command) {
            eprintln!("could not press {name}: {error}");
        }
    });
}

/// The exe of the app being followed, for its volume.
#[cfg(windows)]
fn followed_exe(app: &AppHandle) -> Option<String> {
    let state = app.state::<MediaState>();
    let state = state.0.lock().ok()?;
    let session = state.current()?;
    app_core::audio::exe_name_for(&session.app, &session.id)
}

/// On a Mac, the player's session: Music and Spotify each have a volume.
#[cfg(target_os = "macos")]
fn followed_exe(app: &AppHandle) -> Option<String> {
    let state = app.state::<MediaState>();
    let state = state.0.lock().ok()?;
    state.current().map(|session| session.id.clone())
}

/// How loud the followed app is in the Windows mixer; none when it has no
/// sound there to change (it has not played yet, or it is not on Windows).
#[tauri::command(async)]
pub fn player_volume(app: AppHandle) -> Option<app_core::audio::volume::AppVolume> {
    #[cfg(any(windows, target_os = "macos"))]
    {
        let exe = followed_exe(&app)?;
        app_core::audio::volume::app_volume(&exe).unwrap_or_else(|error| {
            eprintln!("could not read the volume: {error}");
            None
        })
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = app;
        None
    }
}

/// Sets how loud the followed app is, and whether it is muted, in the Windows
/// mixer; answers how it is now. Only the app's own volume changes, never the
/// whole computer's.
#[tauri::command(async)]
pub fn player_set_volume(app: AppHandle, level: f64, muted: bool) -> Option<app_core::audio::volume::AppVolume> {
    let level = app_core::audio::volume::level(level)?;
    // A test copy changes nothing in the real players.
    #[cfg(debug_assertions)]
    if std::env::var_os("APP_OPEN_LOG").is_some() {
        eprintln!("volume asked: {level} muted {muted}");
        return Some(app_core::audio::volume::AppVolume { level, muted });
    }
    #[cfg(any(windows, target_os = "macos"))]
    {
        let exe = followed_exe(&app)?;
        let wanted = app_core::audio::volume::AppVolume { level, muted };
        app_core::audio::volume::set_app_volume(&exe, wanted).unwrap_or_else(|error| {
            eprintln!("could not set the volume: {error}");
            None
        })
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (app, muted);
        None
    }
}

/// The page asks for the window to become this shape.
#[tauri::command(async)]
pub fn player_shape(app: AppHandle, shape: String) {
    let number = match shape.as_str() {
        "bar" => 1,
        "card" => 2,
        _ => 0,
    };
    app.state::<Player>().shape.store(number, Ordering::Relaxed);
    overlays::sync(&app);
}

/// Follows this source; none lets the app pick. A source that is not there is ignored.
#[tauri::command(async)]
pub fn player_source(app: AppHandle, id: Option<String>) {
    let known = app.state::<MediaState>().0.lock().is_ok_and(|state| match &id {
        Some(id) => state.sessions().iter().any(|session| &session.id == id),
        None => true,
    });
    if known {
        tray::choose_source(&app, id);
    }
}

/// One of the page's switches was flipped.
#[tauri::command(async)]
pub fn player_setting(app: AppHandle, name: String, on: bool) {
    tray::change_settings(&app, |settings| match name.as_str() {
        "light" => settings.light_on = on,
        "lyrics" => settings.lyrics_on = on,
        "icon" => settings.icon_on = on,
        "fullscreen" => settings.hide_for_fullscreen = on,
        "calm" => settings.switch_calm(on),
        _ => {}
    });
}

/// Brings what the player page shows in line with the state and the settings.
/// Call after every change to either, off the main thread.
pub fn sync(app: &AppHandle) {
    let time = now_ms(app);
    let settings = app.state::<SettingsState>().0.lock().map(|s| s.clone()).unwrap_or_default();
    let (session, active, sources) = shown_session(app, &settings);
    let key = session.as_ref().and_then(|session| song_key(session, settings.safe_mode));
    // The DJ talking has no albums: the last artist's stay.
    let dj = session.as_ref().is_some_and(|session| session.dj_talking());
    let artist = key.as_ref().map(|key| lead_artist(&key.artist)).filter(|artist| !artist.is_empty());
    let album = key.as_ref().map(|key| key.album.clone()).unwrap_or_default();
    let player = app.state::<Player>();
    let look = settings_state(app, &settings, player.glass.load(Ordering::Relaxed));

    // Decide under the lock, tell the page after it.
    let mut tell_song = None;
    let mut tell_clock = None;
    let mut tell_albums = None;
    let mut tell_look = None;
    let mut tell_sources = None;
    let mut ask = None;
    let mut fetch = None;
    {
        let mut now = player.now.lock().unwrap_or_else(|e| e.into_inner());
        if now.song != key {
            now.song = key;
            tell_song = Some(session.as_ref().and_then(|session| song_state(session, settings.safe_mode)));
        }
        if now.clock.observe(session.as_ref(), time, wall_ms()) {
            tell_clock = Some(ClockState {
                position_ms: now.clock.position(time),
                playing: now.clock.playing(),
            });
        }
        if now.settings.as_ref() != Some(&look) {
            now.settings = Some(look.clone());
            tell_look = Some(look);
        }
        if now.sources.as_ref() != Some(&sources) {
            now.sources = Some(sources.clone());
            tell_sources = Some(sources);
        }

        // An artist is not asked about while nothing plays. Albums already
        // held stay through a pause, so resuming does not ask again.
        let wanted = if dj {
            now.albums.key().cloned()
        } else {
            artist.clone().filter(|artist| active || now.albums.key() == Some(artist))
        };
        match now.albums.want(wanted) {
            Want::Same => {}
            want => {
                now.covers.clear();
                now.fetched_for = None;
                tell_albums = Some(AlbumsState::default());
                // No ticket: covers still on their way for the last artist are dropped.
                now.ticket = 0;
                if let (Want::Ask(ticket), Some(artist)) = (want, artist) {
                    now.ticket = ticket;
                    ask = Some((artist, ticket));
                }
            }
        }
        // Once the albums are known, the covers around the song's album are
        // fetched: once per album.
        if !dj && !now.albums.waiting() && !now.albums.value().is_empty() {
            let wanted = (now.ticket, album.clone());
            if now.fetched_for.as_ref() != Some(&wanted) {
                let (shown, _) = arrange(now.albums.value().clone(), &album, MOST_COVERS);
                let missing: Vec<String> = shown
                    .into_iter()
                    .map(|album| album.cover_url)
                    .filter(|url| !now.covers.contains_key(url))
                    .collect();
                now.fetched_for = Some(wanted.clone());
                if missing.is_empty() {
                    tell_albums = Some(albums_state(&now, &album));
                } else {
                    fetch = Some((wanted, missing));
                }
            }
        }
    }

    if let Some(song) = tell_song {
        let _ = app.emit(SONG_EVENT, song);
        crate::dj::song_changed(app, session.as_ref().is_some_and(|session| session.app == SourceApp::Spotify));
    }
    if let Some(clock) = tell_clock {
        let _ = app.emit(CLOCK_EVENT, clock);
    }
    if let Some(look) = tell_look {
        let _ = app.emit(SETTINGS_EVENT, look);
    }
    if let Some(sources) = tell_sources {
        let _ = app.emit(SOURCES_EVENT, sources);
    }
    if let Some(albums) = tell_albums {
        let _ = app.emit(ALBUMS_EVENT, albums);
    }
    if let Some((artist, ticket)) = ask {
        ask_albums(app, artist, ticket);
    }
    if let Some((wanted, missing)) = fetch {
        fetch_covers(app, wanted, missing);
    }
}

fn catalog(player: &Player) -> Source {
    player.catalog.get_or_init(|| Arc::new(Itunes::new())).clone()
}

/// Asks for the artist's albums on a thread of its own and hands the answer
/// in, unless the artist has changed by then.
fn ask_albums(app: &AppHandle, artist: String, ticket: u64) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(SETTLE);
        let player = app.state::<Player>();
        let still_wanted =
            player.now.lock().map(|now| now.albums.still_wanted(ticket)).unwrap_or(false);
        if !still_wanted {
            return;
        }
        // An artist's albums are kept on disk for two weeks ("none" for two days).
        let key = artist.to_lowercase();
        let kept = crate::cache::get::<Vec<Album>>("albums", &key, 14 * crate::cache::DAY)
            .filter(|albums| !albums.is_empty())
            .or_else(|| crate::cache::get("albums", &key, 2 * crate::cache::DAY));
        let albums = kept.unwrap_or_else(|| match catalog(&player).albums(&artist) {
            Ok(albums) => {
                crate::cache::put("albums", &key, &albums);
                albums
            }
            Err(error) => {
                eprintln!("could not get the albums: {error}");
                Vec::new()
            }
        });
        #[cfg(debug_assertions)]
        eprintln!("albums: {} found", albums.len());
        let kept =
            player.now.lock().map(|mut now| now.albums.answer(ticket, albums)).unwrap_or(false);
        // The covers are fetched from the thread that keeps everything in line.
        if kept {
            if let Ok(waker) = app.state::<Waker>().0.lock() {
                let _ = waker.send(Wake::Look);
            }
        }
    });
}

/// Fetches the covers at `missing` on a thread of its own, keeps them unless
/// the artist has changed by then, and shows them unless the album has.
fn fetch_covers(app: &AppHandle, wanted: (u64, String), missing: Vec<String>) {
    let app = app.clone();
    std::thread::spawn(move || {
        let player = app.state::<Player>();
        let catalog = catalog(&player);
        let mut fetched = Vec::new();
        for url in missing {
            let same_artist = player.now.lock().map(|now| now.ticket == wanted.0).unwrap_or(false);
            if !same_artist {
                return;
            }
            // Covers do not change: kept on disk for half a year.
            let address = bigger_cover(&url, COVER_PIXELS);
            if let Some(bytes) = crate::cache::get_bytes("cover", &address, 180 * crate::cache::DAY) {
                fetched.push((url, data_url(&bytes)));
                continue;
            }
            match catalog.cover(&address) {
                Ok(bytes) => {
                    crate::cache::put_bytes("cover", &address, &bytes);
                    fetched.push((url, data_url(&bytes)));
                }
                Err(error) => eprintln!("could not get a cover: {error}"),
            }
        }
        let albums = {
            let Ok(mut now) = player.now.lock() else {
                return;
            };
            if now.ticket != wanted.0 || now.albums.waiting() {
                return;
            }
            now.covers.extend(fetched);
            (now.fetched_for.as_ref() == Some(&wanted)).then(|| albums_state(&now, &wanted.1))
        };
        if let Some(albums) = albums {
            let _ = app.emit(ALBUMS_EVENT, albums);
        }
    });
}
