//! Opening a song in the app the user listens on, by a link that app has
//! registered with the system. The app only ever opens links built here.

use crate::catalog::spotify::is_spotify_id;
use crate::catalog::{is_apple_music_page, is_plain_in_a_page};
use crate::media::SourceApp;
use crate::words::{letters_and_digits, without_brackets};

#[cfg(windows)]
pub mod windows;
/// Hands a link, or a folder, to the system; a Mac build adds `macos.rs` with the same names.
#[cfg(windows)]
pub use windows::{open, show_folder};
/// Presses a button in another program's window, through the system's
/// accessibility interface: nothing is clicked, typed or brought to the front.
#[cfg(windows)]
mod press;
#[cfg(windows)]
pub use press::{note_windows, press_button, put_windows_back, NotedWindows};

const SPOTIFY_SEARCH: &str = "spotify:search:";
const SPOTIFY_TRACK: &str = "spotify:track:";
const APPLE_MUSIC: &str = "music://music.apple.com/";
/// The longest link that is opened.
const MOST_LINK_CHARS: usize = 600;
/// The longest the words searched for may be once written into a link.
const MOST_WORDS_CHARS: usize = 400;

/// The link that opens a song in `app`: the song's own page when `page` (its
/// address in Apple Music) is known and the app is Apple Music, else the app's
/// own search for the song. `None` for an app that cannot be opened this way.
pub fn link_for(app: &SourceApp, title: &str, artist: &str, page: Option<&str>) -> Option<String> {
    let title = title.trim();
    if title.is_empty() {
        return None;
    }
    let words = format!("{} {title}", artist.trim());
    let words = encoded(words.trim());
    let link = match app {
        SourceApp::Spotify => format!("{SPOTIFY_SEARCH}{words}"),
        SourceApp::AppleMusic => match page.filter(|page| is_apple_music_page(page)) {
            Some(page) => page.replacen("https://", "music://", 1),
            None => format!("{APPLE_MUSIC}search?term={words}"),
        },
        // A song cannot be opened in a browser tab from here, nor in an app
        // this one knows nothing about.
        SourceApp::Browser(_) | SourceApp::Other(_) => return None,
    };
    may_open(&link).then_some(link)
}

/// Whether `link` is one of the two shapes this app builds. Checked again
/// right before a link is handed to the system.
pub fn may_open(link: &str) -> bool {
    if link.len() > MOST_LINK_CHARS {
        return false;
    }
    if let Some(rest) = link.strip_prefix(SPOTIFY_TRACK) {
        return is_spotify_id(rest);
    }
    if let Some(words) = link.strip_prefix(SPOTIFY_SEARCH) {
        return !words.is_empty() && words.chars().all(|c| is_unreserved(c) || c == '%');
    }
    match link.strip_prefix(APPLE_MUSIC) {
        Some(rest) => !rest.is_empty() && rest.chars().all(is_plain_in_a_page),
        None => false,
    }
}

/// The link that opens the Spotify song `id` itself. (Spotify shows the song
/// selected on its album's page; it does not start it.)
pub fn spotify_track(id: &str) -> Option<String> {
    is_spotify_id(id).then(|| format!("{SPOTIFY_TRACK}{id}"))
}

/// The name Spotify gives the play button on a song's row: "Play <song> by
/// <artists>", the artists as Spotify writes them, joined by ", ".
pub fn play_button_name(title: &str, artist: &str) -> String {
    format!("Play {} by {}", title.trim(), artist.trim())
}

/// How a program's window is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// Not on screen at all, such as a player closed to the tray.
    Hidden,
    /// Minimised to the taskbar.
    Minimised,
    /// On screen.
    Open,
}

/// How to put back a window that was shown as `was` and is now shown as `now`
/// (opening a link in a program brings its window up): minimised or hidden
/// again, as it was. `None` leaves it as it is.
pub fn put_back(was: Shown, now: Shown) -> Option<Shown> {
    match (was, now) {
        (Shown::Minimised, Shown::Open) => Some(Shown::Minimised),
        (Shown::Hidden, Shown::Open) => Some(Shown::Hidden),
        _ => None,
    }
}

/// Whether the song a player says is playing, `playing`, is the one picked,
/// `picked`, however each writes the name: "Song (feat. X)", "Song - feat. X"
/// and "SONG" are one song.
pub fn is_the_song(picked: &str, playing: &str) -> bool {
    let plain = |name: &str| {
        let lower = name.to_lowercase();
        let cut = without_brackets(&lower);
        letters_and_digits(cut.split(" - ").next().unwrap_or(""))
    };
    let picked = plain(picked);
    !picked.is_empty() && picked == plain(playing)
}

fn is_unreserved(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-._~".contains(c)
}

/// `text` with everything but plain letters, digits and `-._~` written as
/// `%XX`, so it stays one piece of a link whatever it holds. A text too long
/// for a link is cut, between letters.
pub(crate) fn encoded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for letter in text.chars() {
        let mut bytes = [0; 4];
        let piece: String = letter
            .encode_utf8(&mut bytes)
            .bytes()
            .map(|byte| match byte as char {
                plain if is_unreserved(plain) => plain.to_string(),
                _ => format!("%{byte:02X}"),
            })
            .collect();
        if out.len() + piece.len() > MOST_WORDS_CHARS {
            break;
        }
        out.push_str(&piece);
    }
    out
}
