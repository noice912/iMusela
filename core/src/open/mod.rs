//! Opening a song in the app the user listens on, by a link that app has
//! registered with the system. The app only ever opens links built here.

use crate::catalog::spotify::is_spotify_id;
use crate::catalog::{is_apple_music_page, is_plain_in_a_page};
use crate::companion::Site;
use crate::media::SourceApp;
use crate::words::{letters_and_digits, without_brackets};

#[cfg(windows)]
pub mod windows;
/// Hands a link, or a folder, to the system; a Mac build adds `macos.rs` with the same names.
#[cfg(windows)]
pub use windows::{open, show_folder};
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "macos")]
pub use macos::{open, show_displays, show_folder};
/// Presses a button in another program's window, through the system's
/// accessibility interface: nothing is clicked, typed or brought to the front.
#[cfg(windows)]
mod press;
#[cfg(windows)]
pub use press::{
    dj_button, give_focus_back, hold_focus, note_focus, note_windows, press_button, press_button_where, press_row_where, put_windows_back, NotedFocus,
    NotedWindows,
};

const SPOTIFY_SEARCH: &str = "spotify:search:";
const SPOTIFY_TRACK: &str = "spotify:track:";
const APPLE_MUSIC: &str = "music://music.apple.com/";
/// Spotify's DJ (the voice that plays songs picked for the listener and talks
/// between them), which Spotify keeps as a playlist of its own.
const SPOTIFY_DJ: &str = "spotify:playlist:37i9dQZF1EYkqdzj48dyYq";
/// The longest link that is opened.
/// iMusela's own pages on GitHub, opened in the browser from the tray's
/// About menu: the project, what changed, the privacy policy, the terms of
/// use, and a new issue to report a problem.
pub const PROJECT_PAGE: &str = "https://github.com/noice912/iMusela";
pub const CHANGES_PAGE: &str = "https://github.com/noice912/iMusela/blob/main/CHANGELOG.md";
pub const PRIVACY_PAGE: &str = "https://github.com/noice912/iMusela/blob/main/legal/PRIVACY_POLICY.md";
pub const TERMS_PAGE: &str = "https://github.com/noice912/iMusela/blob/main/legal/TERMS_OF_USE.md";
pub const PROBLEM_PAGE: &str = "https://github.com/noice912/iMusela/issues/new/choose";
/// Every guide, grouped; the questions people ask are the first of them.
pub const HELP_PAGE: &str = "https://github.com/noice912/iMusela/blob/main/docs/README.md";
/// The keys of the big screen and the player.
pub const KEYS_PAGE: &str = "https://github.com/noice912/iMusela/blob/main/docs/keyboard.md";
const PROJECT_PAGES: [&str; 7] = [PROJECT_PAGE, HELP_PAGE, KEYS_PAGE, CHANGES_PAGE, PRIVACY_PAGE, TERMS_PAGE, PROBLEM_PAGE];

/// The apps a song can be searched for and played on, by the word the pages
/// use for each: Spotify, Apple Music, the music sites the browser
/// extension reaches, and iMusela itself (see [`crate::inapp`]). Not choosing one means the app being listened on.
pub const PLAY_ON: [&str; 7] = ["spotify", "apple-music", "youtube-music", "soundcloud", "amazon-music", "bandcamp", "imusela"];

/// The app the word `key` names (one of [`PLAY_ON`]); `None` for any other.
pub fn play_on(key: &str) -> Option<SourceApp> {
    match key {
        "spotify" => Some(SourceApp::Spotify),
        "apple-music" => Some(SourceApp::AppleMusic),
        "imusela" => Some(SourceApp::Other(crate::inapp::NAME.to_string())),
        _ => Site::from_key(key).map(|site| SourceApp::Browser(site.name().to_string())),
    }
}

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

/// Whether `link` is one of the shapes this app builds. Checked again right
/// before a link is handed to the system.
pub fn may_open(link: &str) -> bool {
    if link.len() > MOST_LINK_CHARS {
        return false;
    }
    if link == SPOTIFY_DJ || PROJECT_PAGES.contains(&link) {
        return true;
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

/// The link that opens Spotify's DJ.
pub fn spotify_dj() -> String {
    SPOTIFY_DJ.to_string()
}

/// Whether Spotify's button called `name` starts the DJ: the DJ's row in the
/// library ("DJ Pinned Click to start listening", or without "Pinned"), or
/// the play button on the DJ's own page.
pub fn is_dj_button(name: &str) -> bool {
    let name = name.trim().to_lowercase();
    name == "play dj" || (name.starts_with("dj ") && name.ends_with("click to start listening"))
}

/// The part of Spotify's window that holds the DJ's own button while the DJ
/// plays (the round one beside the lyrics button, which asks the DJ for
/// something else).
pub const DJ_BUTTON_AREA: &str = "Now playing bar";
/// The button right after the DJ's own one.
const DJ_BUTTON_NEXT: &str = "Lyrics";

/// Where the DJ's own button is among the parts of Spotify's now playing bar,
/// each given as whether it is a button and its name: Spotify gives it no
/// name, and it comes right before the lyrics button. `None` when it is not
/// there, as when the DJ is not playing.
pub fn dj_button_at(parts: &[(bool, String)]) -> Option<usize> {
    parts.windows(2).position(|pair| {
        let [(button, name), (next_button, next)] = pair else { return false };
        *button && name.trim().is_empty() && *next_button && next == DJ_BUTTON_NEXT
    })
}

/// Whether the row called `row` on an Apple Music page is the song called
/// `title`. Apple Music names a song's row "Track <number> <title>", then
/// "Explicit" when it is, then how long it is ("2 minutes, 5 seconds").
pub fn is_apple_music_row(row: &str, title: &str) -> bool {
    let title = title.trim().to_lowercase();
    let Some(rest) = row.strip_prefix("Track ") else { return false };
    let Some((number, rest)) = rest.split_once(' ') else { return false };
    if title.is_empty() || number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let rest = rest.to_lowercase();
    let Some(after) = rest.strip_prefix(&title) else { return false };
    let after = after.strip_prefix(" explicit").unwrap_or(after);
    after.is_empty() || is_length(after.trim_start())
}

/// Whether `text` starts with how long a song is, as Apple Music says it:
/// "2 minutes, 5 seconds", "1 minute", "45 seconds", "1 hour, 2 minutes".
fn is_length(text: &str) -> bool {
    let mut words = text.split([' ', ',']).filter(|word| !word.is_empty());
    let number = words.next().is_some_and(|word| word.chars().all(|c| c.is_ascii_digit()));
    let unit = words.next().is_some_and(|word| {
        ["hour", "hours", "minute", "minutes", "second", "seconds"].contains(&word)
    });
    number && unit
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

/// What to do so the window that had the focus (a game, say) has it again
/// after a link was opened in another program. `was_minimised` and
/// `is_minimised` say whether that window was and is minimised;
/// `taken_by_program` whether the window in front now is the program's the
/// link was opened in (only then was the focus taken by it, and not given
/// elsewhere by the user).
pub fn focus_back(was_minimised: bool, is_minimised: bool, taken_by_program: bool) -> FocusBack {
    if !taken_by_program {
        FocusBack::Leave
    } else if is_minimised && !was_minimised {
        FocusBack::RestoreAndFocus
    } else {
        FocusBack::Focus
    }
}

/// See [`focus_back`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusBack {
    /// Nothing to do.
    Leave,
    /// Bring it to the front again.
    Focus,
    /// It was minimised when the focus went (as a full-screen game is): restore it, then bring it to the front.
    RestoreAndFocus,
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
