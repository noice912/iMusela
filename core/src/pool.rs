//! The owner's Spotify pool site: friends sign in there with an invite code
//! and their Spotify account. Signed in, iMusela asks it for a song's video
//! (its matching weighs the song's length, and it keeps backups for videos
//! that will not play outside YouTube). iMusela never sees the password: the
//! sign-in is the site's own session cookie, read from the app's own web
//! view, where the site keeps it.

use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};

use crate::inapp::QueuedSong;

/// The name of the site's sign-in cookie.
pub const SESSION_COOKIE: &str = "sp_session";
const SENDER: &str = concat!("iMusela/", env!("CARGO_PKG_VERSION"));
const PATIENCE: Duration = Duration::from_secs(10);
const MOST_BYTES: u64 = 64 * 1024;
const ID_LENGTH: usize = 11;

/// The sign-in among the site's cookies, as (name, value) pairs.
pub fn session_cookie(cookies: impl IntoIterator<Item = (String, String)>) -> Option<String> {
    cookies
        .into_iter()
        .find(|(name, value)| name == SESSION_COOKIE && !value.trim().is_empty())
        .map(|(_, value)| value)
}

/// The videos in the site's answer for a song: its pick, then its backups,
/// each a well-formed id, each once.
pub fn videos_from(answer: &str) -> Vec<String> {
    let Ok(answer) = serde_json::from_str::<Value>(answer) else {
        return Vec::new();
    };
    let backups = answer["alternatives"].as_array().cloned().unwrap_or_default();
    let mut ids: Vec<String> = Vec::new();
    for id in std::iter::once(&answer["videoId"]).chain(backups.iter().map(|backup| &backup["videoId"])) {
        let Some(id) = id.as_str() else { continue };
        let well_formed = id.len() == ID_LENGTH && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if well_formed && !ids.iter().any(|known| known == id) {
            ids.push(id.to_string());
        }
    }
    ids
}

/// Who the site says is signed in.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Me {
    #[serde(default)]
    pub logged_in: bool,
    #[serde(default)]
    pub display_name: Option<String>,
    /// "premium" or "free", once the site knows.
    #[serde(default)]
    pub product: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PoolError {
    /// The site no longer knows this sign-in.
    SignedOut,
    /// Spotify would not give this (a playlist the friend may not read).
    Refused,
    /// The site could not be reached or gave no answer to use.
    Failed(String),
}

/// The pool site at `site` (its address, without a closing slash), asked as
/// the person whose sign-in is `session`.
pub struct Pool {
    site: String,
    session: String,
    agent: Option<ureq::Agent>,
}

impl Pool {
    pub fn new(site: &str, session: &str) -> Pool {
        let agent = native_tls::TlsConnector::new().ok().map(|tls| {
            ureq::AgentBuilder::new().tls_connector(Arc::new(tls)).timeout(PATIENCE).user_agent(SENDER).build()
        });
        Pool { site: site.trim_end_matches('/').to_string(), session: session.to_string(), agent }
    }

    fn request(&self, method: &str, path: &str) -> Result<ureq::Request, PoolError> {
        let agent = self.agent.as_ref().ok_or_else(|| PoolError::Failed("secure connections are not available".into()))?;
        Ok(agent
            .request(method, &format!("{}{path}", self.site))
            .set("Cookie", &format!("{SESSION_COOKIE}={}", self.session)))
    }

    /// The answer's text; "not found" is `None`.
    fn answer(result: Result<ureq::Response, ureq::Error>) -> Result<Option<String>, PoolError> {
        let response = match result {
            Ok(response) => response,
            Err(ureq::Error::Status(401, _)) => return Err(PoolError::SignedOut),
            Err(ureq::Error::Status(404, _)) => return Ok(None),
            Err(ureq::Error::Status(403, _)) => return Err(PoolError::Refused),
            Err(ureq::Error::Status(code, _)) => return Err(PoolError::Failed(format!("the pool answered {code}"))),
            Err(error) => return Err(PoolError::Failed(error.to_string())),
        };
        let mut body = String::new();
        response.into_reader().take(MOST_BYTES).read_to_string(&mut body).map_err(|error| PoolError::Failed(error.to_string()))?;
        Ok(Some(body))
    }

    fn post(&self, path: &str, body: Option<Value>) -> Result<(), PoolError> {
        let request = self.request("POST", path)?;
        let sent = match body {
            Some(body) => request.set("Content-Type", "application/json").send_string(&body.to_string()),
            None => request.call(),
        };
        Self::answer(sent).map(|_| ())
    }

    pub fn me(&self) -> Result<Me, PoolError> {
        let body = Self::answer(self.request("GET", "/api/me")?.call())?.unwrap_or_default();
        serde_json::from_str(&body).map_err(|error| PoolError::Failed(error.to_string()))
    }

    /// The song's videos, best first; empty when the pool found none. `id` is
    /// the song's Spotify id, which the pool keeps its answers by.
    pub fn videos(&self, id: &str, title: &str, artist: &str, duration_ms: Option<u64>) -> Result<Vec<String>, PoolError> {
        let duration = duration_ms.unwrap_or(0).to_string();
        let request = self
            .request("GET", "/api/youtube")?
            .query("id", id)
            .query("title", title)
            .query("artist", artist)
            .query("durationMs", &duration);
        Ok(Self::answer(request.call())?.map(|body| videos_from(&body)).unwrap_or_default())
    }

    /// Tells the pool its video for song `id` would not play, so it moves on to a backup.
    pub fn report_bad(&self, id: &str, video_id: &str) -> Result<(), PoolError> {
        self.post("/api/youtube/bad", Some(json!({ "id": id, "videoId": video_id })))
    }

    /// A key to Spotify for the one signed in, good for about an hour.
    pub fn token(&self) -> Result<String, PoolError> {
        let body = Self::answer(self.request("GET", "/api/token")?.call())?.unwrap_or_default();
        let answer: Value = serde_json::from_str(&body).map_err(|error| PoolError::Failed(error.to_string()))?;
        answer["accessToken"].as_str().map(str::to_string).ok_or_else(|| PoolError::Failed("no key in the answer".into()))
    }

    /// Spotify's answer at `url`, asked through the pool, which keeps answers
    /// to the same question for every friend.
    fn through(&self, url: &str) -> Result<Option<String>, PoolError> {
        Self::answer(self.request("GET", "/api/spotify/proxy")?.query("url", url).call())
    }

    /// The songs of playlist `id`, in its order, without files kept only on
    /// someone's computer. Spotify gives the newer call's songs only to a
    /// playlist's owner, so the older one is asked when it refuses.
    pub fn playlist_songs(&self, id: &str) -> Result<Vec<ListSong>, PoolError> {
        let mut songs = Vec::new();
        let mut newer = true;
        // Counted in Spotify's entries, local files and gaps too, not in songs kept.
        let mut offset = 0;
        while offset < MOST_SONGS {
            let url = if newer {
                format!("{SPOTIFY}/playlists/{id}/items?limit={PAGE}&offset={offset}&fields=total,items(item({FIELDS}),track({FIELDS}))")
            } else {
                format!("{SPOTIFY}/playlists/{id}/tracks?limit={PAGE}&offset={offset}&fields=total,items(track({FIELDS}))")
            };
            let body = match self.through(&url) {
                Err(PoolError::Refused) if newer && offset == 0 => {
                    newer = false;
                    continue;
                }
                answer => answer?.unwrap_or_default(),
            };
            let (page, total) = songs_from(&body);
            let read = page_length(&body);
            songs.extend(page);
            offset += read;
            if read == 0 || offset >= total {
                break;
            }
        }
        Ok(songs)
    }

    /// Ends the sign-in at the pool.
    pub fn sign_out(&self) -> Result<(), PoolError> {
        self.post("/api/logout", None)
    }
}

/// Spotify's Web API.
const SPOTIFY: &str = "https://api.spotify.com/v1";
/// How many Spotify gives at a time.
const PAGE: usize = 50;
/// The most songs read from one list, and the most playlists.
const MOST_SONGS: usize = 1000;
const MOST_PLAYLISTS: usize = 1000;
const FIELDS: &str = "id,name,duration_ms,explicit,is_local,artists(name),album(name,images)";

/// One of the friend's playlists.
#[derive(Clone, Debug, PartialEq)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    /// Whose it is.
    pub owner: String,
    /// How many songs it has.
    pub count: u32,
    pub cover: Option<String>,
}

/// A song of a list, with its album's cover.
#[derive(Clone, Debug, PartialEq)]
pub struct ListSong {
    pub song: QueuedSong,
    pub cover: Option<String>,
    /// Marked explicit by Spotify.
    pub explicit: bool,
}

fn first_picture(images: &Value) -> Option<String> {
    images.as_array()?.first()?["url"].as_str().map(str::to_string)
}

/// The playlists on one of Spotify's pages, and the address of the next page.
pub fn playlists_from(answer: &str) -> (Vec<Playlist>, Option<String>) {
    let Ok(answer) = serde_json::from_str::<Value>(answer) else {
        return (Vec::new(), None);
    };
    let playlists = answer["items"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = item["id"].as_str()?;
                    // Spotify renamed "tracks" to "items" in February 2026.
                    let count = item["items"]["total"].as_u64().or_else(|| item["tracks"]["total"].as_u64()).unwrap_or(0);
                    Some(Playlist {
                        id: id.to_string(),
                        name: item["name"].as_str().unwrap_or_default().to_string(),
                        owner: item["owner"]["display_name"].as_str().unwrap_or_default().to_string(),
                        count: count.try_into().unwrap_or(u32::MAX),
                        cover: first_picture(&item["images"]),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    (playlists, answer["next"].as_str().map(str::to_string))
}

/// How many entries one of Spotify's pages held, local files and gaps too.
fn page_length(answer: &str) -> usize {
    serde_json::from_str::<Value>(answer).ok().and_then(|answer| answer["items"].as_array().map(Vec::len)).unwrap_or(0)
}

/// The songs on one of Spotify's pages of a list, and how many the list has
/// in all. Files kept only on someone's computer are left out.
pub fn songs_from(answer: &str) -> (Vec<ListSong>, usize) {
    let Ok(answer) = serde_json::from_str::<Value>(answer) else {
        return (Vec::new(), 0);
    };
    let total = answer["total"].as_u64().unwrap_or(0) as usize;
    let songs = answer["items"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|entry| {
                    let song = if entry["item"].is_object() { &entry["item"] } else { &entry["track"] };
                    let id = song["id"].as_str()?;
                    if song["is_local"].as_bool() == Some(true) {
                        return None;
                    }
                    let artists: Vec<&str> =
                        song["artists"].as_array().map(|artists| artists.iter().filter_map(|a| a["name"].as_str()).collect()).unwrap_or_default();
                    Some(ListSong {
                        song: QueuedSong {
                            title: song["name"].as_str().unwrap_or_default().to_string(),
                            artist: artists.join(", "),
                            album: song["album"]["name"].as_str().unwrap_or_default().to_string(),
                            spotify_id: Some(id.to_string()),
                            duration_ms: song["duration_ms"].as_u64(),
                        },
                        cover: first_picture(&song["album"]["images"]),
                        explicit: song["explicit"].as_bool().unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    (songs, total)
}

/// The friend's own library at Spotify, asked with the key the pool gives:
/// their playlists and liked songs, which the pool does not pass on.
pub struct Library {
    base: String,
    token: String,
    agent: Option<ureq::Agent>,
}

impl Library {
    pub fn new(token: &str) -> Library {
        Library::at(SPOTIFY, token)
    }

    /// Spotify's API at `base` (a stand-in, in tests).
    pub fn at(base: &str, token: &str) -> Library {
        let agent = native_tls::TlsConnector::new().ok().map(|tls| {
            ureq::AgentBuilder::new().tls_connector(Arc::new(tls)).timeout(PATIENCE).user_agent(SENDER).build()
        });
        Library { base: base.trim_end_matches('/').to_string(), token: token.to_string(), agent }
    }

    /// Spotify's answer at `path` (from after its "/v1").
    fn get(&self, path: &str) -> Result<String, PoolError> {
        let agent = self.agent.as_ref().ok_or_else(|| PoolError::Failed("secure connections are not available".into()))?;
        let request = agent.get(&format!("{}{path}", self.base)).set("Authorization", &format!("Bearer {}", self.token));
        Ok(Pool::answer(request.call())?.unwrap_or_default())
    }

    /// The friend's playlists, theirs and the ones they follow.
    pub fn playlists(&self) -> Result<Vec<Playlist>, PoolError> {
        let mut playlists = Vec::new();
        let mut next = Some("/me/playlists?limit=50".to_string());
        while let Some(path) = next.take() {
            let (page, more) = playlists_from(&self.get(&path)?);
            let read = page.len();
            playlists.extend(page);
            // Only Spotify's own address is followed, so the key goes nowhere else.
            next = more.and_then(|url| url.strip_prefix(SPOTIFY).map(str::to_string)).filter(|_| read > 0 && playlists.len() < MOST_PLAYLISTS);
        }
        Ok(playlists)
    }

    /// The songs the friend liked, newest first.
    pub fn liked_songs(&self) -> Result<Vec<ListSong>, PoolError> {
        let mut songs = Vec::new();
        let mut offset = 0;
        while offset < MOST_SONGS {
            let body = self.get(&format!("/me/tracks?limit={PAGE}&offset={offset}"))?;
            let (page, total) = songs_from(&body);
            let read = page_length(&body);
            songs.extend(page);
            offset += read;
            if read == 0 || offset >= total {
                break;
            }
        }
        Ok(songs)
    }
}
