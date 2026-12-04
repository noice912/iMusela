//! The colours of a music video as it plays, for the big screen's clock and
//! accents: read from the small frames YouTube shows over its own progress
//! bar (its "storyboard"), one every few seconds. Asked once per video, by
//! the video's id alone: its watch page for where the frames are, then a
//! sheet or two of them.

use image::DynamicImage;
use serde::{Deserialize, Serialize};

use crate::net::Web;
use crate::palette::{self, Palette};

const WATCH: &str = "https://www.youtube.com/watch";
/// The watch page is large; the storyboard is in its first part.
const MOST_PAGE_BYTES: u64 = 3 * 1024 * 1024;
const MOST_SHEET_BYTES: u64 = 1024 * 1024;
/// Enough sheets of the largest frames for about half an hour of video.
const MOST_SHEETS: u32 = 100;
const MARK: &str = "\"playerStoryboardSpecRenderer\":{\"spec\":\"";
/// The only place sheets are fetched from, whatever the page says.
const SERVER: &str = "https://i.ytimg.com/";
/// The largest frame and sheet a spec may describe; anything larger is not
/// trusted.
const MOST_SIDE: u32 = 1024;
const MOST_ACROSS: u32 = 32;

/// The video's colours: one frame's (or `None`, for a frame without a vivid
/// colour) every `every_ms`; with `every_ms` 0, spread evenly over the video.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Timeline {
    pub every_ms: u32,
    pub colours: Vec<Option<Palette>>,
}

/// One level of a storyboard: frames `width` by `height`, `count` of them,
/// `cols` by `rows` to a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Storyboard {
    base: String,
    name: String,
    sigh: String,
    pub width: u32,
    pub height: u32,
    pub count: u32,
    pub cols: u32,
    pub rows: u32,
    pub every_ms: u32,
}

/// The storyboard spec in a watch page, unescaped.
pub fn spec_in(page: &str) -> Option<String> {
    let start = page.find(MARK)? + MARK.len();
    let end = start + page[start..].find('"')?;
    Some(page[start..end].replace("\\u0026", "&").replace("\\/", "/"))
}

impl Storyboard {
    /// The level with the largest frames (the last: every few seconds, as
    /// detailed as YouTube has them). `None` for anything malformed.
    pub fn parse(spec: &str) -> Option<Storyboard> {
        let mut parts = spec.split('|');
        let base = parts.next()?;
        let levels: Vec<&str> = parts.collect();
        let level = levels.len().checked_sub(1)?;
        let fields: Vec<&str> = levels.get(level)?.split('#').collect();
        if fields.len() < 8 {
            return None;
        }
        let number = |at: usize| fields[at].parse::<u32>().ok();
        let board = Storyboard {
            base: base.replace("$L", &level.to_string()),
            name: fields[6].to_string(),
            sigh: fields[7].to_string(),
            width: number(0)?,
            height: number(1)?,
            count: number(2)?,
            cols: number(3)?,
            rows: number(4)?,
            every_ms: number(5)?,
        };
        // The page is someone else's: fetch only from YouTube's own picture
        // server, with names of plain characters, and sizes within reason
        // (which also keeps every product below well inside a u32).
        let plain = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b"$_-".contains(&b));
        let sizes = [board.width, board.height, board.count, board.cols, board.rows];
        let sane = sizes.iter().all(|&size| size > 0)
            && board.width <= MOST_SIDE
            && board.height <= MOST_SIDE
            && board.cols <= MOST_ACROSS
            && board.rows <= MOST_ACROSS
            && board.count <= board.cols * board.rows * MOST_SHEETS;
        (sane
            && board.base.starts_with(SERVER)
            && board.base.contains("$N")
            && plain(&board.name)
            && plain(&board.sigh))
            .then_some(board)
    }

    fn per_sheet(&self) -> u32 {
        self.cols * self.rows
    }

    /// Where each sheet of frames is, in order (at most a hundred).
    pub fn sheet_urls(&self) -> Vec<String> {
        let sheets = self.count.div_ceil(self.per_sheet()).min(MOST_SHEETS);
        let join = if self.base.contains('?') { '&' } else { '?' };
        (0..sheets)
            .map(|sheet| {
                let name = self.name.replace("$M", &sheet.to_string());
                format!("{}{join}sigh={}", self.base.replace("$N", &name), self.sigh)
            })
            .collect()
    }

    /// The colours of the frames on sheet `sheet`, in order.
    pub fn frames(&self, picture: &DynamicImage, sheet: u32) -> Vec<Option<Palette>> {
        let first = sheet * self.per_sheet();
        let here = self.count.saturating_sub(first).min(self.per_sheet());
        (0..here)
            .map(|at| {
                let (x, y) = ((at % self.cols) * self.width, (at / self.cols) * self.height);
                if x + self.width > picture.width() || y + self.height > picture.height() {
                    return None;
                }
                palette::vivid_image(&picture.crop_imm(x, y, self.width, self.height))
            })
            .collect()
    }
}

/// Whether `id` looks like a YouTube video id, so nothing else goes in a URL.
pub fn is_video_id(id: &str) -> bool {
    id.len() == 11 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// The colours of video `id` as it plays. A sheet that cannot be had leaves
/// its frames `None`, so the rest stay in their places.
pub fn timeline(web: &Web, id: &str) -> Result<Timeline, String> {
    if !is_video_id(id) {
        return Err("not a video id".to_string());
    }
    let page = web.text(WATCH, &[("v", id)], MOST_PAGE_BYTES)?;
    let board = spec_in(&page).and_then(|spec| Storyboard::parse(&spec)).ok_or("no storyboard")?;
    let mut colours = Vec::new();
    for (sheet, url) in board.sheet_urls().iter().enumerate() {
        let sheet = sheet as u32;
        let picture = web.bytes(url, MOST_SHEET_BYTES).ok().and_then(|bytes| image::load_from_memory(&bytes).ok());
        match picture {
            Some(picture) => colours.extend(board.frames(&picture, sheet)),
            None => {
                let here = board.count.saturating_sub(sheet * board.per_sheet()).min(board.per_sheet());
                colours.extend((0..here).map(|_| None));
            }
        }
    }
    Ok(Timeline { every_ms: board.every_ms, colours })
}
