//! Search and Continue Playing, for the player page: songs from Apple's public
//! catalogue, the app's own list of what was listened to, and opening a song
//! in the app the user listens on. The names and shapes must match
//! `src/lib/events.ts`.

use crate::player::shown_name;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use std::time::{Duration, Instant};

use app_core::{
    inapp::QueuedSong,
    pool::{Library, ListSong, Playlist, PoolError},
    catalog::{itunes::Itunes, spotify::SpotifySearch, FoundSong},
    companion::{play_first_message, watch_message, Site},
    history::{self, cover_name, stray_covers, History, Played},
    media::{artist_and_album, source_app_from_id, SourceApp},
    net::Web,
    open::{is_apple_music_row, is_dj_button, is_the_song, link_for, play_button_name, spotify_dj, spotify_track},
    picture::{data_url, thumbnail},
    video::song_video,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::{now_ms, overlays, tray, MediaState, SettingsState};

const HISTORY_EVENT: &str = "player:history";
/// How many pixels a kept cover is on its longer side.
const COVER_SIZE: u32 = 320;

pub struct Search {
    history: Mutex<History>,
    /// Where the history is kept; `None` when the system gives no place for it.
    file: Option<PathBuf>,
    /// Where the songs' covers are kept, beside it.
    covers: Option<PathBuf>,
    /// The songs last found, so a pick names one of them by its place and the
    /// page never hands a link back.
    found: Mutex<Vec<FoundSong>>,
    /// The songs of the album last opened on the big screen's shelf, kept
    /// apart from the songs found, so a search does not move them.
    album: Mutex<Vec<FoundSong>>,
    /// The friend's playlists from the pool, Liked Songs first, as last listed.
    playlists: Mutex<Vec<Playlist>>,
    /// The songs of the playlist last opened.
    list: Mutex<Vec<ListSong>>,
    /// Made at the first search, so an app that never searches holds nothing.
    catalog: OnceLock<Itunes>,
    /// Spotify's own search, through the app's search server; `None` in a
    /// build made without one.
    spotify: OnceLock<Option<SpotifySearch>>,
}

/// How long a song picked in Spotify has to start once its play button is
/// pressed, before the user is asked to press play.
const START_WITHIN: Duration = Duration::from_millis(3500);
/// How long Spotify has to show the song's row (and its play button) after
/// the song is opened there.
const PRESS_WITHIN: Duration = Duration::from_secs(5);
/// Spotify's program, whose window holds the play buttons.
const SPOTIFY_PROGRAM: &str = "Spotify.exe";
/// Apple Music's program, whose window holds the songs' rows.
const APPLE_MUSIC_PROGRAM: &str = "AppleMusic.exe";

/// The search server's address, built into the app (`APP_SEARCH_SERVER` when
/// it is built). A debug build may take it from its surroundings instead, for
/// tests. Only a secure address is used, or this computer's own in a debug build.
fn search_server() -> Option<String> {
    #[cfg(debug_assertions)]
    if let Ok(server) = std::env::var("APP_SEARCH_SERVER") {
        return (server.starts_with("https://") || server.starts_with("http://127.0.0.1:")).then_some(server);
    }
    option_env!("APP_SEARCH_SERVER").filter(|server| server.starts_with("https://")).map(str::to_string)
}

impl Search {
    /// Reads the history kept beside the settings.
    pub fn load(app: &AppHandle) -> Search {
        let file = app.path().app_config_dir().ok().map(|dir| dir.join("history.json"));
        let covers = file.as_deref().and_then(Path::parent).map(|dir| dir.join("covers"));
        let history = file.as_deref().map(history::load).unwrap_or_default();
        Search {
            history: Mutex::new(history),
            file,
            covers,
            found: Mutex::default(),
            album: Mutex::default(),
            playlists: Mutex::default(),
            list: Mutex::default(),
            catalog: OnceLock::new(),
            spotify: OnceLock::new(),
        }
    }
}

#[derive(Clone, Serialize)]
pub struct SongRow {
    title: String,
    artist: String,
    album: String,
    /// A small picture on Apple's picture servers; empty when there is none.
    cover: String,
    /// Marked explicit by the catalogue: the row shows an "E".
    explicit: bool,
}

#[derive(Clone, Serialize)]
pub struct SearchAnswer {
    songs: Vec<SongRow>,
    /// True when the catalogue could not be asked (no internet, say).
    failed: bool,
    /// How many songs found safe mode left out, as explicit.
    hidden: usize,
}

#[derive(Clone, Serialize)]
pub struct PlayedRow {
    title: String,
    artist: String,
    /// The app it played in, by name.
    app: String,
    /// The cover the player showed while it played, as a picture for the page;
    /// `None` when there was none.
    cover: Option<String>,
    /// When it was last heard, in milliseconds since 1970; 0 when not known.
    at_ms: u64,
}

#[derive(Clone, Serialize)]
pub struct OpenAnswer {
    pub(crate) opened: bool,
    /// What to tell the user, in a few words.
    pub(crate) said: String,
}

/// The rows of Continue Playing; in safe mode, with swearing in the names masked.
fn played_rows(history: &History, covers: Option<&Path>, safe: bool) -> Vec<PlayedRow> {
    history
        .list()
        .iter()
        .map(|song| PlayedRow {
            title: shown_name(&song.title, safe),
            artist: shown_name(&song.artist, safe),
            app: tray::app_name(&source_app_from_id(&song.app)),
            cover: covers
                .and_then(|dir| std::fs::read(dir.join(cover_name(song))).ok())
                .filter(|bytes| !bytes.is_empty())
                .map(|bytes| data_url(&bytes)),
            at_ms: song.at_ms,
        })
        .collect()
}

/// Keeps a small copy of the cover of `song`, which just joined the list, and
/// lets go of the covers of songs that left it.
fn keep_cover(covers: &Path, song: &Played, artwork: Option<&[u8]>, history: &History) {
    if let Some(small) = artwork.and_then(|bytes| thumbnail(bytes, COVER_SIZE)) {
        let kept = std::fs::create_dir_all(covers).and_then(|()| std::fs::write(covers.join(cover_name(song)), small));
        if let Err(error) = kept {
            eprintln!("could not keep a cover: {error}");
        }
    }
    remove_stray_covers(covers, history);
}

/// Removes the kept covers of songs no longer in the history.
fn remove_stray_covers(covers: &Path, history: &History) {
    let files: Vec<String> = std::fs::read_dir(covers)
        .map(|entries| entries.flatten().filter_map(|entry| entry.file_name().into_string().ok()).collect())
        .unwrap_or_default();
    for stray in stray_covers(files.iter().map(String::as_str), history) {
        let _ = std::fs::remove_file(covers.join(stray));
    }
}

/// Tells the history what is playing, and keeps the file and the page in step
/// when a song joins it. Call after every change to the media state, off the
/// main thread.
pub fn sync(app: &AppHandle) {
    // Continue Playing is part of the player and the big screen: with both off,
    // nothing is noted.
    let on = app.state::<SettingsState>().0.lock().map(|s| s.player_on).unwrap_or(false)
        || crate::link::big_screen_anywhere();
    let seen = app.state::<MediaState>().0.lock().ok().and_then(|state| {
        // The DJ talking between songs is not something to play again.
        let session = state.current().filter(|session| on && !session.dj_talking())?;
        let track = session.track.as_ref()?;
        let played = Played {
            title: track.title.clone(),
            artist: track.artist.clone(),
            album: track.album.clone(),
            app: session.id.clone(),
            at_ms: crate::lyrics::wall_ms(),
        };
        Some((played, session.playing, track.artwork.clone()))
    });
    let search = app.state::<Search>();
    let rows = {
        let mut history = search.history.lock().unwrap_or_else(|e| e.into_inner());
        if !history.see(now_ms(app), seen.as_ref().map(|(song, playing, _)| (song, *playing))) {
            return;
        }
        if let Some(file) = &search.file {
            if let Err(error) = history::save(file, &history) {
                eprintln!("could not save the history: {error}");
            }
        }
        if let (Some(covers), Some((song, _, artwork))) = (&search.covers, &seen) {
            keep_cover(covers, song, artwork.as_deref(), &history);
        }
        played_rows(&history, search.covers.as_deref(), crate::safe_mode(app))
    };
    let _ = app.emit(HISTORY_EVENT, rows);
}

/// The user asked to forget the song at `index` of Continue Playing, shown as
/// `title` (so a list that changed meanwhile does not lose another song).
#[tauri::command(async)]
pub fn player_forget(app: AppHandle, search: tauri::State<'_, Search>, index: usize, title: String) {
    let safe = crate::safe_mode(&app);
    {
        let mut history = search.history.lock().unwrap_or_else(|e| e.into_inner());
        let same = history.list().get(index).is_some_and(|song| shown_name(&song.title, safe) == title);
        if !same || history.forget(index).is_none() {
            return;
        }
        if let Some(file) = &search.file {
            if let Err(error) = history::save(file, &history) {
                eprintln!("could not save the history: {error}");
            }
        }
        if let Some(covers) = &search.covers {
            remove_stray_covers(covers, &history);
        }
    }
    tell_history(&app);
}

/// Tells the pages Continue Playing again, after safe mode was switched.
pub fn tell_history(app: &AppHandle) {
    let search = app.state::<Search>();
    let rows = search
        .history
        .lock()
        .map(|history| played_rows(&history, search.covers.as_deref(), crate::safe_mode(app)))
        .unwrap_or_default();
    let _ = app.emit(HISTORY_EVENT, rows);
}

/// Forgets Continue Playing: the list, its file and its covers. From the
/// tray, off the main thread.
pub fn clear_history(app: &AppHandle) {
    let search = app.state::<Search>();
    {
        let mut history = search.history.lock().unwrap_or_else(|e| e.into_inner());
        history.clear();
        if let Some(file) = &search.file {
            if let Err(error) = history::save(file, &history) {
                eprintln!("could not save the history: {error}");
            }
        }
        if let Some(covers) = &search.covers {
            remove_stray_covers(covers, &history);
        }
    }
    let _ = app.emit(HISTORY_EVENT, Vec::<PlayedRow>::new());
}

/// The app the user is listening on now, if anything plays.
fn listening_on(app: &AppHandle) -> Option<SourceApp> {
    let app_now = app.state::<MediaState>().0.lock().ok()?.current().map(|session| session.app.clone())?;
    Some(stand_in(&app_now))
}

/// The app to search for songs and play them on: the one the user chose
/// (`on`, one of [`app_core::open::PLAY_ON`]), else the one listened on now.
fn play_target(app: &AppHandle, on: Option<&str>) -> Option<SourceApp> {
    on.and_then(app_core::open::play_on).or_else(|| listening_on(app))
}

/// The user typed in the search field. Only what they typed is sent: to
/// Spotify's search (through the app's search server) when the songs are to
/// play on Spotify (chosen as `on`, or playing there), so every song found is
/// one Spotify can play; else, or when that fails, to Apple's public catalogue.
#[tauri::command(async)]
pub fn player_search(app: AppHandle, search: tauri::State<'_, Search>, text: String, on: Option<String>) -> SearchAnswer {
    let spotify = (play_target(&app, on.as_deref()) == Some(SourceApp::Spotify))
        .then(|| search.spotify.get_or_init(|| search_server().map(|server| SpotifySearch::new(&server))).as_ref())
        .flatten();
    let from_spotify = spotify.map(|spotify| spotify.songs(&text));
    let answer = match from_spotify {
        Some(Ok(songs)) => Ok(songs),
        Some(Err(error)) => {
            eprintln!("could not search Spotify, so Apple's catalogue instead: {error}");
            search.catalog.get_or_init(Itunes::new).songs(&text)
        }
        None => search.catalog.get_or_init(Itunes::new).songs(&text),
    };
    let failed = answer.is_err();
    let mut songs = answer.unwrap_or_else(|error| {
        eprintln!("could not search: {error}");
        Vec::new()
    });
    // Safe mode, for children: songs marked explicit are left out.
    let before = songs.len();
    if crate::safe_mode(&app) {
        songs.retain(|song| !song.explicit);
    }
    let hidden = before - songs.len();
    let rows = song_rows(&songs, crate::safe_mode(&app));
    if let Ok(mut found) = search.found.lock() {
        *found = songs;
    }
    SearchAnswer { songs: rows, failed, hidden }
}

/// The rows the page shows for `songs`; in safe mode, with swearing masked.
fn song_rows(songs: &[FoundSong], safe: bool) -> Vec<SongRow> {
    songs
        .iter()
        .map(|song| SongRow {
            title: shown_name(&song.title, safe),
            artist: shown_name(&song.artist, safe),
            album: shown_name(&song.album, safe),
            cover: song.cover_url.clone(),
            explicit: song.explicit,
        })
        .collect()
}

/// The songs of the album called `title` by `artist`, for the big screen's
/// shelf, in the album's order. Only the two names are sent, to Apple's public
/// catalogue; an album's songs are kept on disk for two weeks.
#[tauri::command(async)]
pub fn player_album(app: AppHandle, search: tauri::State<'_, Search>, title: String, artist: String) -> SearchAnswer {
    // The albums on the shelf are the lead artist's: "A feat. B" is A's.
    let artist = app_core::catalog::lead_artist(&artist);
    let key = format!("{}|{}", artist.trim().to_lowercase(), title.trim().to_lowercase());
    let kept = crate::cache::get::<Vec<FoundSong>>("album-songs", &key, 14 * crate::cache::DAY).filter(|songs| !songs.is_empty());
    let answer = match kept {
        Some(songs) => Ok(songs),
        None => search.catalog.get_or_init(Itunes::new).album_songs(&artist, &title).inspect(|songs| {
            if !songs.is_empty() {
                crate::cache::put("album-songs", &key, songs);
            }
        }),
    };
    let failed = answer.is_err();
    let mut songs = answer.unwrap_or_else(|error| {
        eprintln!("could not get the album's songs: {error}");
        Vec::new()
    });
    let before = songs.len();
    if crate::safe_mode(&app) {
        songs.retain(|song| !song.explicit);
    }
    let hidden = before - songs.len();
    let rows = song_rows(&songs, crate::safe_mode(&app));
    if let Ok(mut album) = search.album.lock() {
        *album = songs;
    }
    SearchAnswer { songs: rows, failed, hidden }
}

/// The user picked the song at `index` of the album opened on the shelf: it is
/// played as a song found by searching is; in iMusela, with the rest of the
/// album after it.
#[tauri::command(async)]
pub fn player_album_open(app: AppHandle, search: tauri::State<'_, Search>, index: usize, on: Option<String>) -> OpenAnswer {
    let album = search.album.lock().map(|album| album.clone()).unwrap_or_default();
    let Some(song) = album.get(index).cloned() else {
        return OpenAnswer { opened: false, said: "That album is gone; open it again.".into() };
    };
    if play_target(&app, on.as_deref()).is_some_and(|target| is_in_app(&target)) {
        let songs = album
            .into_iter()
            .map(|song| QueuedSong { title: song.title, artist: song.artist, album: song.album, spotify_id: song.spotify_id, duration_ms: None })
            .collect();
        return in_app_answer(crate::engine::play_list(&app, songs, index));
    }
    open_song(&app, &search, song, on.as_deref())
}

/// Liked Songs, which is not a playlist at Spotify but is listed as one.
const LIKED: &str = "liked";

/// One of the friend's playlists, as listed.
#[derive(Clone, Serialize)]
pub struct PlaylistRow {
    name: String,
    /// What it is: how many songs, and whose.
    under: String,
    /// Its picture, on Spotify's picture servers; empty when there is none.
    cover: String,
}

#[derive(Clone, Serialize)]
pub struct PlaylistsAnswer {
    playlists: Vec<PlaylistRow>,
    /// True when the pool or Spotify could not be asked.
    failed: bool,
}

/// Whether the friend is signed in to the pool, so their playlists can be listed.
#[tauri::command(async)]
pub fn player_pool(app: AppHandle) -> bool {
    matches!(crate::pool::status(&app), crate::pool::Status::SignedIn(_))
}

/// Spotify's key for the one signed in to the pool, and its library there.
fn library(app: &AppHandle) -> Result<(app_core::pool::Pool, Library), PoolError> {
    let pool = crate::pool::client(app).ok_or(PoolError::SignedOut)?;
    let token = pool.token()?;
    // A debug build may ask a stand-in for Spotify on this computer, for tests.
    #[cfg(debug_assertions)]
    if let Ok(base) = std::env::var("APP_SPOTIFY_API") {
        if base.starts_with("http://127.0.0.1:") {
            return Ok((pool, Library::at(&base, &token)));
        }
    }
    Ok((pool, Library::new(&token)))
}

fn noted(app: &AppHandle, error: PoolError, what: &str) {
    if error == PoolError::SignedOut {
        crate::pool::signed_out(app);
    }
    eprintln!("could not get {what}: {error:?}");
}

/// The friend's playlists, Liked Songs first, from Spotify with the pool's key.
#[tauri::command(async)]
pub fn player_playlists(app: AppHandle, search: tauri::State<'_, Search>) -> PlaylistsAnswer {
    let safe = crate::safe_mode(&app);
    let found = library(&app).and_then(|(_, library)| library.playlists());
    let failed = found.is_err();
    let mut playlists = vec![Playlist { id: LIKED.into(), name: "Liked Songs".into(), owner: String::new(), count: 0, cover: None }];
    match found {
        Ok(found) => playlists.extend(found),
        Err(error) => {
            noted(&app, error, "the playlists");
            playlists.clear();
        }
    }
    let rows = playlists
        .iter()
        .map(|playlist| PlaylistRow {
            name: shown_name(&playlist.name, safe),
            under: if playlist.id == LIKED {
                "The songs you liked".to_string()
            } else {
                let songs = if playlist.count == 1 { "1 song".to_string() } else { format!("{} songs", playlist.count) };
                if playlist.owner.is_empty() { songs } else { format!("{songs} · {}", shown_name(&playlist.owner, safe)) }
            },
            cover: playlist.cover.clone().unwrap_or_default(),
        })
        .collect();
    if let Ok(mut kept) = search.playlists.lock() {
        *kept = playlists;
    }
    PlaylistsAnswer { playlists: rows, failed }
}

/// The songs of the playlist at `index` of the list, in its order.
#[tauri::command(async)]
pub fn player_playlist(app: AppHandle, search: tauri::State<'_, Search>, index: usize) -> SearchAnswer {
    let Some(playlist) = search.playlists.lock().ok().and_then(|kept| kept.get(index).cloned()) else {
        return SearchAnswer { songs: Vec::new(), failed: true, hidden: 0 };
    };
    let found = library(&app).and_then(|(pool, library)| {
        if playlist.id == LIKED { library.liked_songs() } else { pool.playlist_songs(&playlist.id) }
    });
    let failed = found.is_err();
    let mut songs = found.unwrap_or_else(|error| {
        noted(&app, error, "the playlist's songs");
        Vec::new()
    });
    let safe = crate::safe_mode(&app);
    let before = songs.len();
    if safe {
        songs.retain(|song| !song.explicit);
    }
    let hidden = before - songs.len();
    let rows = songs
        .iter()
        .map(|song| SongRow {
            title: shown_name(&song.song.title, safe),
            artist: shown_name(&song.song.artist, safe),
            album: shown_name(&song.song.album, safe),
            cover: song.cover.clone().unwrap_or_default(),
            explicit: song.explicit,
        })
        .collect();
    if let Ok(mut list) = search.list.lock() {
        *list = songs;
    }
    SearchAnswer { songs: rows, failed, hidden }
}

/// Plays the playlist opened in iMusela, from its song at `index`.
#[tauri::command(async)]
pub fn player_playlist_open(app: AppHandle, search: tauri::State<'_, Search>, index: usize) -> OpenAnswer {
    let songs: Vec<QueuedSong> = search.list.lock().map(|list| list.iter().map(|song| song.song.clone()).collect()).unwrap_or_default();
    if index >= songs.len() {
        return OpenAnswer { opened: false, said: "That playlist is gone; open it again.".into() };
    }
    in_app_answer(crate::engine::play_list(&app, songs, index))
}

/// The user picked the search result at `index`: it is opened in the app they
/// chose to play on (`on`), else the one they are listening on.
#[tauri::command(async)]
pub fn player_open(app: AppHandle, search: tauri::State<'_, Search>, index: usize, on: Option<String>) -> OpenAnswer {
    let Some(song) = search.found.lock().ok().and_then(|found| found.get(index).cloned()) else {
        return OpenAnswer { opened: false, said: "That song is gone; search again.".into() };
    };
    open_song(&app, &search, song, on.as_deref())
}

/// The same song in Spotify's own catalogue, for a song found in Apple's: by
/// its name and its artist, so that Spotify plays it rather than showing a search.
fn on_spotify(search: &Search, song: &FoundSong) -> Option<String> {
    let spotify = search.spotify.get_or_init(|| search_server().map(|server| SpotifySearch::new(&server))).as_ref()?;
    let found = spotify
        .songs(&format!("{} {}", song.title, song.artist))
        .map_err(|error| eprintln!("could not find the song in Spotify: {error}"))
        .ok()?;
    found
        .into_iter()
        .find(|candidate| is_the_song(&song.title, &candidate.title) && is_the_song(&song.artist, &candidate.artist))
        .and_then(|candidate| candidate.spotify_id)
}

/// Plays `song` in the app chosen to play on (`on`), else the one listened on.
fn open_song(app: &AppHandle, search: &Search, mut song: FoundSong, on: Option<&str>) -> OpenAnswer {
    let app = app.clone();
    let Some(listening_on) = play_target(&app, on) else {
        return OpenAnswer { opened: false, said: "Nothing is playing. Pick an app to play on.".into() };
    };
    if listening_on == SourceApp::Spotify && song.spotify_id.is_none() {
        song.spotify_id = on_spotify(search, &song);
    }
    if let (SourceApp::Spotify, Some(id)) = (&listening_on, &song.spotify_id) {
        return play_on_spotify(&app, id, &song.title, &song.artist);
    }
    if let SourceApp::Browser(site_name) = &listening_on {
        if let Some(site) = Site::from_name(site_name) {
            return play_in_browser(&app, site, &song.title, &song.artist);
        }
    }
    if listening_on == SourceApp::AppleMusic {
        return play_on_apple_music(&app, &song.title, &song.artist, &song.page);
    }
    if is_in_app(&listening_on) {
        return play_in_app(&app, search, &song);
    }
    open_in(&app, &listening_on, &song.title, &song.artist, Some(&song.page))
}

/// Whether songs picked are played in iMusela itself.
fn is_in_app(app: &SourceApp) -> bool {
    *app == SourceApp::Other(app_core::inapp::NAME.to_string())
}

/// Plays the song in iMusela's own player (see [`crate::engine`]). Signed in
/// to the pool, the song's Spotify id is looked for, which the pool asks for.
fn play_in_app(app: &AppHandle, search: &Search, song: &FoundSong) -> OpenAnswer {
    let signed_in = matches!(crate::pool::status(app), crate::pool::Status::SignedIn(_));
    let spotify_id = song.spotify_id.clone().or_else(|| signed_in.then(|| on_spotify(search, song)).flatten());
    let queued = QueuedSong {
        title: song.title.clone(),
        artist: song.artist.clone(),
        album: song.album.clone(),
        spotify_id,
        duration_ms: None,
    };
    in_app_answer(crate::engine::play(app, queued))
}

fn in_app_answer(played: Result<(), String>) -> OpenAnswer {
    match played {
        Ok(()) => OpenAnswer { opened: true, said: "Playing in iMusela.".into() },
        Err(said) => OpenAnswer { opened: false, said },
    }
}

/// Plays the Spotify song `id` itself, called `title` by `artist` as Spotify
/// writes them. Opening a song's link in Spotify only shows it, selected, on
/// its album's page; so the play button on that song's row is then pressed,
/// the way a screen reader presses it (nothing is clicked or brought to the
/// front). Opening the link may bring Spotify's window up and take the focus
/// (from a full-screen game, say): other programs are kept from taking the
/// focus meanwhile, and once the song is playing a window that was minimised
/// (or closed to the tray) goes back and the focus returns to where it was.
/// If it still has not started, the user is asked to press play, with Spotify up.
fn play_on_spotify(app: &AppHandle, id: &str, title: &str, artist: &str) -> OpenAnswer {
    let Some(link) = spotify_track(id) else {
        return OpenAnswer { opened: false, said: "That song cannot be opened.".into() };
    };
    #[cfg(target_os = "macos")]
    if ask_spotify(&link) && starts_playing(app, title, START_WITHIN) {
        return OpenAnswer { opened: true, said: "Playing in Spotify.".into() };
    }
    let before = Before::note(SPOTIFY_PROGRAM);
    if let Err(error) = hand_over(&link) {
        eprintln!("could not open the song: {error}");
        return OpenAnswer { opened: false, said: "Spotify could not be opened.".into() };
    }
    // Picking the song that already plays: its button says Pause, not Play.
    if starts_playing(app, title, Duration::ZERO) {
        before.put_back();
        return OpenAnswer { opened: true, said: "Playing in Spotify.".into() };
    }
    match press_play(&play_button_name(title, artist)) {
        Ok(true) => before.put_back(),
        Ok(false) => eprintln!("Spotify did not show the song's play button"),
        Err(error) => eprintln!("could not press Spotify's play button: {error}"),
    }
    if starts_playing(app, title, START_WITHIN) {
        OpenAnswer { opened: true, said: "Playing in Spotify.".into() }
    } else {
        OpenAnswer { opened: true, said: "Opened in Spotify. Press play there.".into() }
    }
}

/// On a Mac Spotify plays a link when asked by script; no button has to be
/// pressed. False when it would not. A test copy that writes its links down
/// (`APP_OPEN_LOG`) asks nothing.
#[cfg(target_os = "macos")]
fn ask_spotify(link: &str) -> bool {
    #[cfg(debug_assertions)]
    if std::env::var_os("APP_OPEN_LOG").is_some() {
        return false;
    }
    app_core::media::macos::play_in_spotify(link)
        .inspect_err(|error| eprintln!("Spotify would not play the link: {error}"))
        .is_ok()
}

/// How long Spotify has to come up and show the DJ once its link is opened (it
/// may not have been running).
const DJ_PRESS_WITHIN: Duration = Duration::from_secs(10);

/// The user asked for Spotify's DJ. Spotify gives other apps no way to start
/// it, so its own button is pressed, the way a screen reader presses it: first
/// the DJ's row in Spotify's library, where it already shows, so nothing comes
/// up at all; else the DJ's page is opened and the button pressed there. As
/// with a song, Spotify's windows and the focus are put back once it plays.
#[tauri::command(async)]
pub fn player_dj(app: AppHandle) -> OpenAnswer {
    let was = playing_now(&app);
    #[cfg(target_os = "macos")]
    if ask_spotify(&spotify_dj()) && dj_starts(&app, was.as_deref(), START_WITHIN) {
        return OpenAnswer { opened: true, said: "DJ X is on in Spotify.".into() };
    }
    let before = Before::note(SPOTIFY_PROGRAM);
    let mut pressed = press(Press::Dj, Duration::ZERO);
    if !matches!(pressed, Ok(true)) {
        if let Err(error) = hand_over(&spotify_dj()) {
            eprintln!("could not open the DJ: {error}");
            return OpenAnswer { opened: false, said: "Spotify could not be opened.".into() };
        }
        pressed = press(Press::Dj, DJ_PRESS_WITHIN);
    }
    match pressed {
        Ok(true) => {}
        Ok(false) => eprintln!("Spotify did not show the DJ's button"),
        Err(error) => eprintln!("could not press the DJ's button: {error}"),
    }
    if dj_starts(&app, was.as_deref(), START_WITHIN) {
        before.put_back();
        OpenAnswer { opened: true, said: "DJ X is on in Spotify.".into() }
    } else {
        OpenAnswer { opened: true, said: "Opened the DJ in Spotify. Press play there.".into() }
    }
}

/// The title of what Spotify plays now, if it is playing.
fn playing_now(app: &AppHandle) -> Option<String> {
    let state = app.state::<MediaState>();
    let state = state.0.lock().ok()?;
    let session = state.current().filter(|session| session.playing && session.app == SourceApp::Spotify)?;
    session.track.as_ref().map(|track| track.title.clone())
}

/// Whether, within `within`, Spotify plays something other than `was` (what
/// it played before the DJ was asked for), or the DJ is talking.
fn dj_starts(app: &AppHandle, was: Option<&str>, within: Duration) -> bool {
    let until = Instant::now() + within;
    loop {
        let started = app.state::<MediaState>().0.lock().ok().is_some_and(|state| {
            state.current().is_some_and(|session| {
                session.app == SourceApp::Spotify
                    && session.playing
                    && (session.dj_talking()
                        || session.track.as_ref().is_some_and(|track| was != Some(track.title.as_str())))
            })
        });
        if started {
            return true;
        }
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Plays the song called `title` in Apple Music, from its page there (`page`,
/// its address in Apple's catalogue). Opening the page only shows the album
/// the song is on, so the song's row there is then pressed, the way a screen
/// reader presses it; Apple Music's window and the focus are put back as for
/// Spotify (see [`play_on_spotify`]).
fn play_on_apple_music(app: &AppHandle, title: &str, artist: &str, page: &str) -> OpenAnswer {
    let Some(link) = link_for(&SourceApp::AppleMusic, title, artist, Some(page)) else {
        return OpenAnswer { opened: false, said: "That song cannot be opened.".into() };
    };
    let before = Before::note(APPLE_MUSIC_PROGRAM);
    if let Err(error) = hand_over(&link) {
        eprintln!("could not open the song: {error}");
        return OpenAnswer { opened: false, said: "Apple Music could not be opened.".into() };
    }
    if starts_playing(app, title, Duration::ZERO) {
        before.put_back();
        return OpenAnswer { opened: true, said: "Playing in Apple Music.".into() };
    }
    match press(Press::AppleMusicRow(title), PRESS_WITHIN) {
        Ok(true) => before.put_back(),
        Ok(false) => eprintln!("Apple Music did not show the song's row"),
        Err(error) => eprintln!("could not press the song's row in Apple Music: {error}"),
    }
    if starts_playing(app, title, START_WITHIN) {
        OpenAnswer { opened: true, said: "Playing in Apple Music.".into() }
    } else {
        OpenAnswer { opened: true, said: "Opened in Apple Music. Press play there.".into() }
    }
}

/// A player as it was before a song is opened there: how its windows were
/// shown and which window had the focus (a full-screen game, say). While this
/// is held, other programs may not take the focus; dropping it lets them again.
/// A test copy that writes its links down (`APP_OPEN_LOG`) notes and holds
/// nothing, so no test ever touches the real player or the focus.
struct Before {
    /// The player's program.
    program: &'static str,
    #[cfg(windows)]
    windows: Option<app_core::open::NotedWindows>,
    #[cfg(windows)]
    focus: Option<app_core::open::NotedFocus>,
}

impl Before {
    fn note(program: &'static str) -> Before {
        #[cfg(debug_assertions)]
        if std::env::var_os("APP_OPEN_LOG").is_some() {
            return Before {
                program,
                #[cfg(windows)]
                windows: None,
                #[cfg(windows)]
                focus: None,
            };
        }
        #[cfg(windows)]
        {
            let before = Before {
                program,
                windows: Some(app_core::open::note_windows(program)),
                focus: app_core::open::note_focus(),
            };
            app_core::open::hold_focus(true);
            before
        }
        #[cfg(not(windows))]
        Before { program }
    }

    /// The player's windows minimised (or hidden) again if they were, and the
    /// focus given back to the window that had it if the player took it.
    fn put_back(&self) {
        #[cfg(windows)]
        {
            app_core::open::hold_focus(false);
            if let Some(windows) = &self.windows {
                app_core::open::put_windows_back(windows);
            }
            if let Some(focus) = &self.focus {
                app_core::open::give_focus_back(focus, self.program);
            }
        }
    }
}

impl Drop for Before {
    fn drop(&mut self) {
        #[cfg(windows)]
        if self.windows.is_some() {
            app_core::open::hold_focus(false);
        }
    }
}

/// A button in a player to press.
enum Press<'a> {
    /// Spotify's button called exactly this.
    Named(&'a str),
    /// Spotify's button that starts the DJ.
    Dj,
    /// The row of the song called this on an Apple Music page.
    AppleMusicRow(&'a str),
}

/// Presses Spotify's button called `name`.
fn press_play(name: &str) -> Result<bool, String> {
    press(Press::Named(name), PRESS_WITHIN)
}

/// Presses a button in a player, looking for it until `within` has passed. A
/// test copy that writes its links down (`APP_OPEN_LOG`) writes this down too,
/// and presses nothing.
fn press(button: Press, within: Duration) -> Result<bool, String> {
    #[cfg(debug_assertions)]
    if let Some(log) = std::env::var_os("APP_OPEN_LOG") {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
            .map_err(|error| error.to_string())?;
        let name = match button {
            Press::Named(name) => name,
            Press::Dj => "the DJ",
            Press::AppleMusicRow(title) => title,
        };
        writeln!(file, "press: {name}").map_err(|error| error.to_string())?;
        return Ok(true);
    }
    #[cfg(windows)]
    return match button {
        Press::Named(name) => app_core::open::press_button(SPOTIFY_PROGRAM, name, within),
        Press::Dj => app_core::open::press_button_where(SPOTIFY_PROGRAM, is_dj_button, within),
        Press::AppleMusicRow(title) => {
            let title = title.to_string();
            app_core::open::press_row_where(APPLE_MUSIC_PROGRAM, move |row| is_apple_music_row(row, &title), within)
        }
    };
    #[cfg(not(windows))]
    Ok(false)
}

/// Whether, within `within`, the song called `title` is what plays.
fn starts_playing(app: &AppHandle, title: &str, within: Duration) -> bool {
    let until = Instant::now() + within;
    loop {
        let playing = app.state::<MediaState>().0.lock().ok().is_some_and(|state| {
            state.current().is_some_and(|session| {
                session.playing && session.track.as_ref().is_some_and(|track| is_the_song(title, &track.title))
            })
        });
        if playing {
            return true;
        }
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Plays the song in the browser tab of `site`: YouTube Music is sent to the
/// song's own video (found on YouTube by its title and artist alone);
/// SoundCloud opens its search for tracks and plays the first; Amazon Music
/// and Bandcamp open their search, where the user picks.
fn play_in_browser(app: &AppHandle, site: Site, title: &str, artist: &str) -> OpenAnswer {
    let name = site.name();
    let video = match site {
        Site::YoutubeMusic => song_video(&Web::new(), title, artist).unwrap_or_else(|error| {
            eprintln!("could not find the song's video: {error}");
            None
        }),
        _ => None,
    };
    let words = format!("{artist} {title}");
    let (message, said) = match video.as_deref().and_then(watch_message) {
        Some(message) => (message, format!("Playing on {name}.")),
        None if site == Site::SoundCloud => {
            (play_first_message(site, words.trim()), format!("Playing on {name}."))
        }
        None => (play_first_message(site, words.trim()), format!("Searching {name}. Pick the song there.")),
    };
    if crate::companion::tell_browser(app, site, &message) {
        OpenAnswer { opened: true, said }
    } else {
        OpenAnswer { opened: false, said: format!("{name} could not be reached in the browser.") }
    }
}

/// What was listened to, newest first; asked when the search opens.
#[tauri::command(async)]
pub fn player_history(app: AppHandle, search: tauri::State<'_, Search>) -> Vec<PlayedRow> {
    let safe = crate::safe_mode(&app);
    search.history.lock().map(|history| played_rows(&history, search.covers.as_deref(), safe)).unwrap_or_default()
}

/// The user picked the song at `index` of Continue Playing: it is opened in
/// the app it played in.
#[tauri::command(async)]
pub fn player_resume(app: AppHandle, search: tauri::State<'_, Search>, index: usize) -> OpenAnswer {
    let Some(song) = search.history.lock().ok().and_then(|history| history.list().get(index).cloned())
    else {
        return OpenAnswer { opened: false, said: "That song is gone.".into() };
    };
    let played_in = stand_in(&source_app_from_id(&song.app));
    if app_core::inapp::is_engine(&song.app) {
        let (artist, album) = (song.artist.clone(), song.album.clone());
        let found = FoundSong {
            title: song.title.clone(),
            artist,
            album,
            page: String::new(),
            cover_url: String::new(),
            spotify_id: None,
            explicit: false,
        };
        return play_in_app(&app, &search, &found);
    }
    if played_in == SourceApp::Spotify {
        // Found again in Spotify's own catalogue, so the song itself is played.
        let spotify = search.spotify.get_or_init(|| search_server().map(|server| SpotifySearch::new(&server)));
        let found = spotify.as_ref().and_then(|spotify| spotify.songs(&format!("{} {}", song.artist, song.title)).ok());
        let same = found.into_iter().flatten().find(|found| is_the_song(&song.title, &found.title));
        if let Some(found) = same {
            if let Some(id) = &found.spotify_id {
                // Spotify's own names, which its play button is named by.
                return play_on_spotify(&app, id, &found.title, &found.artist);
            }
        }
    }
    if played_in == SourceApp::AppleMusic {
        // Found again in Apple's catalogue by its artist and title (the user
        // agreed to this), so its page is opened and the song itself played.
        // A song noted before Apple Music's artist and album were told apart
        // has both in its artist.
        let (artist, _) = artist_and_album(&SourceApp::AppleMusic, &song.artist, &song.album);
        let found = search.catalog.get_or_init(Itunes::new).songs(&format!("{artist} {}", song.title)).ok();
        let same = found.into_iter().flatten().find(|found| is_the_song(&song.title, &found.title));
        if let Some(found) = same {
            // Apple Music's own names, which its rows are named by.
            return play_on_apple_music(&app, &found.title, &found.artist, &found.page);
        }
    }
    if let SourceApp::Browser(site_name) = &played_in {
        if let Some(site) = Site::from_name(site_name) {
            return play_in_browser(&app, site, &song.title, &song.artist);
        }
    }
    open_in(&app, &played_in, &song.title, &song.artist, None)
}

/// The search field opened or closed: while it is open the player's window
/// may take the keyboard.
#[tauri::command(async)]
pub fn player_typing(app: AppHandle, on: bool) {
    overlays::set_typing(&app, on);
}

fn open_in(
    app: &AppHandle,
    listening_on: &SourceApp,
    title: &str,
    artist: &str,
    page: Option<&str>,
) -> OpenAnswer {
    let listening_on = stand_in(listening_on);
    let name = tray::app_name(&listening_on);
    // A music site in the browser: its own search is opened in its tab.
    if let SourceApp::Browser(site_name) = &listening_on {
        if let Some(site) = app_core::companion::Site::from_name(site_name) {
            let words = format!("{artist} {title}");
            return if crate::companion::search_on(app, site, words.trim()) {
                OpenAnswer { opened: true, said: format!("Searching {name}. Pick the song there.") }
            } else {
                OpenAnswer { opened: false, said: format!("{name} could not be reached in the browser.") }
            };
        }
    }
    let Some(link) = link_for(&listening_on, title, artist, page) else {
        return OpenAnswer {
            opened: false,
            said: format!("A song cannot be opened in {name} yet. Spotify and Apple Music can."),
        };
    };
    match hand_over(&link) {
        Ok(()) => OpenAnswer { opened: true, said: format!("Opened in {name}. Press play there.") },
        Err(error) => {
            eprintln!("could not open the song: {error}");
            OpenAnswer { opened: false, said: format!("{name} could not be opened.") }
        }
    }
}

/// A debug build can pretend the song plays in another app (`APP_OPEN_AS` set
/// to `spotify` or `applemusic`), so opening can be tried with the stand-in player.
fn stand_in(listening_on: &SourceApp) -> SourceApp {
    #[cfg(debug_assertions)]
    match std::env::var("APP_OPEN_AS").as_deref() {
        Ok("spotify") => return SourceApp::Spotify,
        Ok("applemusic") => return SourceApp::AppleMusic,
        _ => {}
    }
    listening_on.clone()
}

/// Hands the link to the system. A debug build writes it to the file named in
/// `APP_OPEN_LOG` instead, so tests never take over a real player.
fn hand_over(link: &str) -> Result<(), String> {
    #[cfg(debug_assertions)]
    if let Some(log) = std::env::var_os("APP_OPEN_LOG") {
        use std::io::Write;
        if !app_core::open::may_open(link) {
            return Err("not a link this app opens".to_string());
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
            .map_err(|error| error.to_string())?;
        return writeln!(file, "{link}").map_err(|error| error.to_string());
    }
    app_core::open::open(link)
}
