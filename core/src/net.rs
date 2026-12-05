//! The few plain web requests the app makes: one or two when a song starts,
//! never on a loop. Every answer is read only up to a limit.

use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

/// Public services ask every program to say what it is. Nothing about the user.
const SENDER: &str = concat!("iMusela/", env!("CARGO_PKG_VERSION"));
const PATIENCE: Duration = Duration::from_secs(8);

pub struct Web {
    /// `None` when this computer's secure connections could not be set up.
    agent: Option<ureq::Agent>,
}

impl Web {
    pub fn new() -> Web {
        let agent = native_tls::TlsConnector::new().ok().map(|tls| {
            ureq::AgentBuilder::new()
                .tls_connector(Arc::new(tls))
                .timeout(PATIENCE)
                .user_agent(SENDER)
                .build()
        });
        Web { agent }
    }

    /// The answer's body as text, at most `most` bytes of it. An answer of
    /// "not found" is an empty text, not an error.
    pub fn text(&self, url: &str, query: &[(&str, &str)], most: u64) -> Result<String, String> {
        match self.get(url, query)? {
            Some(answer) => {
                let mut body = String::new();
                answer
                    .into_reader()
                    .take(most)
                    .read_to_string(&mut body)
                    .map_err(|err| err.to_string())?;
                Ok(body)
            }
            None => Ok(String::new()),
        }
    }

    /// The answer's body as bytes. An answer longer than `most` bytes is an error.
    pub fn bytes(&self, url: &str, most: u64) -> Result<Vec<u8>, String> {
        let answer = self.get(url, &[])?.ok_or("not found")?;
        let mut body = Vec::new();
        answer.into_reader().take(most + 1).read_to_end(&mut body).map_err(|err| err.to_string())?;
        if body.len() as u64 > most {
            return Err("the answer is too large".to_string());
        }
        Ok(body)
    }

    fn get(&self, url: &str, query: &[(&str, &str)]) -> Result<Option<ureq::Response>, String> {
        let agent = self.agent.as_ref().ok_or("secure connections are not available")?;
        let mut request = agent.get(url);
        for (name, value) in query {
            request = request.query(name, value);
        }
        match request.call() {
            Ok(answer) => Ok(Some(answer)),
            Err(ureq::Error::Status(404, _)) => Ok(None),
            Err(err) => Err(err.to_string()),
        }
    }
}

impl Default for Web {
    fn default() -> Self {
        Self::new()
    }
}
