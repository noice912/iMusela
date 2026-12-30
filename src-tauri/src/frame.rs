//! The page that holds YouTube's player on a Mac. YouTube plays only inside a
//! page with a web address, and an app's own pages on a Mac have none
//! (`tauri://localhost`; on Windows they are `http://tauri.localhost`). So
//! this one page is served to this computer alone, at `http://localhost` and
//! a port the system picks. It holds nothing but the frame, and passes on what
//! the app's page and YouTube's player say to each other.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::OnceLock;
use std::time::Duration;

const PAGE: &str = include_str!("frame.html");
/// The longest request read; a browser's are far shorter.
const MOST: usize = 16 * 1024;

/// The page's address (`http://localhost:<port>`), served from the first time
/// it is asked for.
pub fn home() -> Option<&'static str> {
    static HOME: OnceLock<Option<String>> = OnceLock::new();
    HOME.get_or_init(|| match serve() {
        Ok(port) => Some(format!("http://localhost:{port}")),
        Err(error) => {
            eprintln!("no videos: their page could not be served: {error}");
            None
        }
    })
    .as_deref()
}

fn serve() -> std::io::Result<u16> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    std::thread::Builder::new().name("video-page".into()).spawn(move || {
        for visitor in listener.incoming().flatten() {
            // One at a time: the page is small, and asked for once per video.
            let _ = answer(visitor, port);
        }
    })?;
    Ok(port)
}

fn answer(mut visitor: TcpStream, port: u16) -> std::io::Result<()> {
    visitor.set_read_timeout(Some(Duration::from_secs(2)))?;
    visitor.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut request = Vec::new();
    let mut part = [0u8; 2048];
    while !request.windows(4).any(|end| end == b"\r\n\r\n") {
        let got = visitor.read(&mut part)?;
        if got == 0 || request.len() + got > MOST {
            return Ok(());
        }
        request.extend_from_slice(&part[..got]);
    }
    visitor.write_all(reply(&String::from_utf8_lossy(&request), port).as_bytes())
}

fn reply(request: &str, port: u16) -> String {
    let mut lines = request.lines();
    let asked = lines.next().unwrap_or_default();
    let host = lines
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("host"))
        .map(|(_, value)| value.trim());
    // Only by its own name, and only the one page.
    if !asked.starts_with("GET / ") || host != Some(format!("localhost:{port}").as_str()) {
        return "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into();
    }
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\
         Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; \
         frame-src https://www.youtube-nocookie.com\r\n\
         X-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{PAGE}",
        PAGE.len()
    )
}

#[cfg(test)]
mod tests {
    use super::reply;

    #[test]
    fn only_the_one_page_is_served_and_only_by_its_own_name() {
        assert!(reply("GET / HTTP/1.1\r\nHost: localhost:5\r\n\r\n", 5).starts_with("HTTP/1.1 200"));
        for wrong in [
            "GET /x HTTP/1.1\r\nHost: localhost:5\r\n\r\n",
            "POST / HTTP/1.1\r\nHost: localhost:5\r\n\r\n",
            "GET / HTTP/1.1\r\nHost: evil.example:5\r\n\r\n",
            "GET / HTTP/1.1\r\n\r\n",
            "",
        ] {
            assert!(reply(wrong, 5).starts_with("HTTP/1.1 404"), "{wrong:?}");
        }
    }
}
