use std::{fs, io, path::Path};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub light_on: bool,
    pub displays_off: Vec<String>,
    pub followed_source: Option<String>,
    pub calm: CalmMode,
    pub hide_for_fullscreen: bool,
    pub icon_on: bool,
    pub lyrics_on: bool,
    /// The display that shows the lyrics; `None` means the main one.
    pub lyrics_display: Option<String>,
    pub player_on: bool,
    /// Listen for the browser extension (YouTube Music, SoundCloud, Amazon Music,
    /// Bandcamp).
    pub companion_on: bool,
    /// The cover, moving slowly, behind the desktop icons while music plays.
    /// Off until it has been seen working on screen (docs/measurements.md, phase 7).
    pub wallpaper_on: bool,
    /// The first-run welcome has been shown.
    pub welcomed: bool,
    /// The big screen: the player, cover flow, clock and lyrics filling the
    /// second monitor.
    pub stage_on: bool,
    /// With only one monitor, the big screen covers it (only when asked).
    pub stage_here: bool,
    /// With only one monitor, and not asked to cover it, the big screen opens
    /// in a window of its own, as other apps do.
    pub stage_window: bool,
    /// Where that window was last left, in physical pixels.
    pub stage_window_place: Option<WindowPlace>,
    /// When the exact lyrics are not found, search more ways (YouTube's names
    /// tidied, a few seconds' leeway) and settle for lyrics without times.
    pub lyrics_deeper: bool,
    /// The big screen in a TV's own browser, over the home network (see `link`).
    pub tv_link: bool,
    /// The code the TV's address ends in; made the first time, then kept so a
    /// bookmark on the TV keeps working.
    pub tv_link_code: Option<String>,
    /// The sessions given to browsers let in with the code (see `link`), kept
    /// so the TV stays let in after the app restarts.
    pub tv_link_sessions: Vec<String>,
    /// Safe mode, for children: swearing in the lyrics masked, no music
    /// videos, no grown-up emojis, and no songs marked explicit in search.
    pub safe_mode: bool,
    /// How big the lyrics on the desktop are.
    pub lyrics_size: LyricsSize,
    /// Which side of the screen the lyrics on the desktop sit on.
    pub lyrics_side: LyricsSide,
    /// How many lines the lyrics on the desktop show: the one being sung, and
    /// up to two before it.
    pub lyrics_lines: LyricsLines,
    /// What calm was before the big screen's moon set it to Always, to go
    /// back to when the moon is switched off.
    pub calm_before: CalmMode,
    /// The lyrics on the desktop go while the music is paused (otherwise
    /// they dim).
    pub lyrics_hide_paused: bool,
    /// Lyrics in step with the song: while it plays, the lyrics on the desktop
    /// and the big screen are told where it is every second and put
    /// themselves right, so they never fall behind.
    pub lyrics_sync: bool,
    /// The light around the big screen as a ragged edge with sparks drifting
    /// off it, rather than a smooth glow.
    pub light_sparks: bool,
    /// The Sound sheet: the equaliser, the effects and the user's presets.
    pub sound: crate::sound::Sound,
}

/// How many lines the lyrics on the desktop show.
/// Where a window of the app's own sits, in physical pixels.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct WindowPlace {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum LyricsLines {
    One,
    Two,
    #[default]
    Three,
}

impl LyricsLines {
    /// The number of lines.
    pub fn count(self) -> u8 {
        match self {
            LyricsLines::One => 1,
            LyricsLines::Two => 2,
            LyricsLines::Three => 3,
        }
    }
}

/// Which side of the screen the lyrics on the desktop sit on.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum LyricsSide {
    Left,
    Middle,
    #[default]
    Right,
}

/// How big the lyrics on the desktop are.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum LyricsSize {
    Small,
    #[default]
    Medium,
    Large,
    /// For reading across a room.
    #[serde(rename = "extra-large")]
    ExtraLarge,
}

impl LyricsSize {
    /// How many times the medium size the lyrics are drawn.
    pub fn scale(self) -> f32 {
        match self {
            LyricsSize::Small => 0.75,
            LyricsSize::Medium => 1.0,
            LyricsSize::Large => 1.3,
            LyricsSize::ExtraLarge => 1.6,
        }
    }
}

/// When the light runs in its calmer, cheaper mode.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CalmMode {
    /// On battery or in Energy Saver.
    #[default]
    Auto,
    Always,
    Never,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            light_on: true,
            displays_off: Vec::new(),
            followed_source: None,
            calm: CalmMode::Auto,
            hide_for_fullscreen: true,
            icon_on: true,
            lyrics_on: true,
            lyrics_display: None,
            player_on: true,
            companion_on: false,
            wallpaper_on: false,
            welcomed: false,
            stage_on: true,
            stage_here: false,
            stage_window: true,
            stage_window_place: None,
            lyrics_deeper: true,
            tv_link: false,
            tv_link_code: None,
            tv_link_sessions: Vec::new(),
            safe_mode: false,
            lyrics_size: LyricsSize::Medium,
            lyrics_side: LyricsSide::Right,
            lyrics_lines: LyricsLines::Three,
            calm_before: CalmMode::Auto,
            lyrics_hide_paused: false,
            lyrics_sync: true,
            light_sparks: false,
            sound: crate::sound::Sound::default(),
        }
    }
}

impl Settings {
    /// The big screen's moon: on is calm Always; off is calm as it was before.
    pub fn switch_calm(&mut self, on: bool) {
        if on && self.calm != CalmMode::Always {
            self.calm_before = self.calm;
            self.calm = CalmMode::Always;
        } else if !on && self.calm == CalmMode::Always {
            self.calm = if self.calm_before == CalmMode::Always { CalmMode::Auto } else { self.calm_before };
        }
    }

    /// The settings as they were at install, for "Reset all settings": all
    /// but three. The welcome is not shown again, Safe mode stays as it is,
    /// so a reset does not switch it off for a child, and the presets the
    /// user saved in the Sound sheet are kept.
    pub fn reset(&self) -> Settings {
        let sound = crate::sound::Sound { own_presets: self.sound.own_presets.clone(), ..Default::default() };
        Settings { welcomed: self.welcomed, safe_mode: self.safe_mode, sound, ..Settings::default() }
    }
}

/// Reads settings from `path`. Never fails: a missing file gives defaults, and a
/// corrupt file gives defaults after being moved to `settings.bad.json` beside it.
pub fn load(path: &Path) -> Settings {
    let Ok(text) = fs::read_to_string(path) else {
        if path.exists() {
            quarantine(path);
        }
        return Settings::default();
    };
    let mut settings: Settings = serde_json::from_str(&text).unwrap_or_else(|_| {
        quarantine(path);
        Settings::default()
    });
    settings.sound = std::mem::take(&mut settings.sound).normalized();
    settings
}

/// Writes atomically: to a temporary file beside the target, then renamed over it,
/// so a crash mid-write never leaves a half-written settings file.
pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let text = serde_json::to_string_pretty(settings).map_err(io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    let result = fs::write(&tmp, text).and_then(|()| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

fn quarantine(path: &Path) {
    let bad = path.with_file_name("settings.bad.json");
    let _ = fs::remove_file(&bad);
    let _ = fs::rename(path, bad);
}
