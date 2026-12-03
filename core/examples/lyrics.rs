//! Looks one song up in LRCLIB, strictly and then deeper, and prints how many
//! lines came back each way. The words themselves are not printed.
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
    let source = Lrclib::new();
    for deeper in [false, true] {
        let began = std::time::Instant::now();
        let name = if deeper { "deeper" } else { "strict" };
        match source.find(&song, deeper) {
            Ok(lines) => println!("{name}: {} lines in {} ms", lines.len(), began.elapsed().as_millis()),
            Err(err) => println!("{name}: could not ask: {err}"),
        }
    }
}
