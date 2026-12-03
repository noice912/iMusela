//! Looks one song up in LRCLIB and prints how many timed lines came back and
//! when the first few fall. The words themselves are not printed.
//! Usage: lyrics.exe "Title" "Artist" "Album" seconds

fn main() {
    use app_core::lyrics::lrclib::Lrclib;
    use app_core::lyrics::{LyricsSource, Song};

    let args: Vec<String> = std::env::args().skip(1).collect();
    let [title, artist, album, seconds] = args.as_slice() else {
        eprintln!("usage: lyrics \"Title\" \"Artist\" \"Album\" seconds");
        return;
    };
    let song = Song {
        title: title.clone(),
        artist: artist.clone(),
        album: album.clone(),
        duration_ms: seconds.parse::<u64>().unwrap_or(0) * 1000,
    };
    let began = std::time::Instant::now();
    match Lrclib::new().find(&song) {
        Ok(lines) => {
            println!("{} timed lines in {} ms", lines.len(), began.elapsed().as_millis());
            for line in lines.iter().take(5) {
                println!("  {:>7} ms  {} letters", line.at_ms, line.text.chars().count());
            }
        }
        Err(err) => println!("could not ask: {err}"),
    }
}
