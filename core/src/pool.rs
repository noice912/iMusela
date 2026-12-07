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

    /// Ends the sign-in at the pool.
    pub fn sign_out(&self) -> Result<(), PoolError> {
        self.post("/api/logout", None)
    }
}
