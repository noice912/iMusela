//! Finding a song's music video for the big screen's background. Only the
//! song's title and artist are sent, to YouTube's own search page, once per
//! song; the video is then played muted by YouTube's embedded player.

use image::RgbImage;
use serde::{Deserialize, Serialize};

use crate::net::Web;
use crate::palette::{self, Palette};

const SEARCH: &str = "https://www.youtube.com/results";
/// The search page is large; the first results come well within this.
const MOST_BYTES: u64 = 2 * 1024 * 1024;
const MARK: &str = "\"videoId\":\"";
const ID_LENGTH: usize = 11;

/// The video ids on a search page, in the order they appear, each once, at most `most`.
pub fn video_ids(page: &str, most: usize) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    let mut rest = page;
    while ids.len() < most {
        let Some(at) = rest.find(MARK) else { break };
        rest = &rest[at + MARK.len()..];
        let Some(candidate) = rest.get(..ID_LENGTH + 1) else { break };
        let (id, close) = candidate.split_at(ID_LENGTH);
        let well_formed = close == "\""
            && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if well_formed && !ids.iter().any(|known| known == id) {
            ids.push(id.to_string());
        }
    }
    ids
}

/// What is searched for to play a song: the artist and the song.
pub fn song_words(title: &str, artist: &str) -> String {
    [artist.trim(), title.trim()].iter().filter(|part| !part.is_empty()).copied().collect::<Vec<_>>().join(" ")
}

/// The song's first video on YouTube's search page, to play it by; `None`
/// when there is none. Only the song's title and artist are sent.
pub fn song_video(web: &Web, title: &str, artist: &str) -> Result<Option<String>, String> {
    Ok(song_videos(web, title, artist, 1)?.into_iter().next())
}

/// The song's first `most` videos on YouTube's search page, best first, to
/// try one after another. Only the song's title and artist are sent.
pub fn song_videos(web: &Web, title: &str, artist: &str, most: usize) -> Result<Vec<String>, String> {
    let words = song_words(title, artist);
    let page = web.text(SEARCH, &[("search_query", words.as_str())], MOST_BYTES)?;
    Ok(video_ids(&page, most))
}

/// What is searched for: the artist, the song, and "official video".
pub fn search_words(title: &str, artist: &str) -> String {
    [artist.trim(), title.trim(), "official video"]
        .iter()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A video to try, and the shape of its picture (width over height), so the
/// page can enlarge it until the picture, not its black bars, fills the screen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Video {
    pub id: String,
    pub shape: f32,
    /// The colours of the frames from a quarter, half and three quarters
    /// through, in that order; `None` for a frame without a vivid colour.
    /// Empty for a video kept from before colours were read.
    #[serde(default)]
    pub colours: Vec<Option<Palette>>,
}

const WIDE: f32 = 16.0 / 9.0;

/// Up to three candidate videos for the song, best first. Empty when none.
/// Besides the search, three frames YouTube keeps of each video (from a
/// quarter, half and three quarters through) are fetched by the video's id
/// alone, to see the shape of its picture without the bars around it and the
/// colours the big screen's clock and accents follow as the video plays.
pub fn find(web: &Web, title: &str, artist: &str) -> Result<Vec<Video>, String> {
    let words = search_words(title, artist);
    let page = web.text(SEARCH, &[("search_query", words.as_str())], MOST_BYTES)?;
    Ok(video_ids(&page, 3)
        .into_iter()
        .map(|id| {
            let mut shapes = Vec::new();
            let mut colours = Vec::new();
            for frame in ["hq1", "hq2", "hq3"] {
                let bytes = web.bytes(&format!("https://i.ytimg.com/vi/{id}/{frame}.jpg"), 256 * 1024).ok();
                let picture = bytes.as_deref().and_then(|bytes| image::load_from_memory(bytes).ok());
                if let Some(picture) = picture {
                    shapes.push(picture_shape(&picture.to_rgb8()));
                }
                colours.push(bytes.as_deref().and_then(palette::vivid));
            }
            Video { id, shape: middle_shape(shapes), colours }
        })
        .collect())
}

/// The middle one of the shapes seen, so that one dark scene cannot mislead;
/// wide when none were seen.
pub fn middle_shape(mut shapes: Vec<f32>) -> f32 {
    if shapes.is_empty() {
        return WIDE;
    }
    shapes.sort_by(f32::total_cmp);
    shapes[shapes.len() / 2]
}

/// The shape (width over height) of the picture in a video's thumbnail, with
/// the black bars around it left out. A thumbnail with nothing lit counts as wide.
pub fn picture_shape(thumbnail: &RgbImage) -> f32 {
    let (width, height) = thumbnail.dimensions();
    let lit = |x: u32, y: u32| thumbnail.get_pixel(x, y).0.iter().any(|&c| c > 24);
    // A row or column belongs to the picture when a few of its pixels are lit.
    let row_lit = |y: u32| (0..width).filter(|&x| lit(x, y)).count() as u32 * 30 > width;
    let column_lit = |x: u32| (0..height).filter(|&y| lit(x, y)).count() as u32 * 30 > height;
    let (Some(top), Some(bottom)) = ((0..height).find(|&y| row_lit(y)), (0..height).rev().find(|&y| row_lit(y))) else {
        return WIDE;
    };
    let (Some(left), Some(right)) = ((0..width).find(|&x| column_lit(x)), (0..width).rev().find(|&x| column_lit(x))) else {
        return WIDE;
    };
    let shape = (right - left + 1) as f32 / (bottom - top + 1) as f32;
    // From a phone-shot portrait video to the widest film.
    shape.clamp(0.5, 2.4)
}
