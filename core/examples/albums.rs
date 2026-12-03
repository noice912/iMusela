//! Looks an artist's albums up in Apple's public catalogue, to try the lookup.
//!
//!   cargo run -p app-core --example albums -- "Artist" ["Current album"]

fn main() {
    use app_core::catalog::{arrange, bigger_cover, itunes::Itunes, lead_artist, Catalog};

    let mut args = std::env::args().skip(1);
    let artist = lead_artist(&args.next().unwrap_or_default());
    let current = args.next().unwrap_or_default();
    let catalog = Itunes::new();
    let started = std::time::Instant::now();
    match catalog.albums(&artist) {
        Ok(albums) => {
            println!("{} albums by \"{artist}\" in {} ms", albums.len(), started.elapsed().as_millis());
            let (shown, middle) = arrange(albums, &current, 7);
            for (index, album) in shown.iter().enumerate() {
                let mark = if Some(index) == middle { "*" } else { " " };
                println!("{mark} {} {}", album.year.map_or("----".into(), |y| y.to_string()), album.title);
            }
            if let Some(album) = shown.first() {
                let cover = catalog.cover(&bigger_cover(&album.cover_url, 300));
                println!("first cover: {:?}", cover.map(|bytes| bytes.len()));
            }
        }
        Err(error) => println!("could not ask: {error}"),
    }
}
