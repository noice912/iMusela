//! A stand-in music app for checking the light without touching a real player.
//! It plays a steady 120-beats-a-minute click track, very quietly, and shows up
//! to Windows as a media session with a title and a two-colour cover.
//!
//!   cargo run -p app-core --example test_player -- [volume] [steps ...]
//!
//! A step is `play`, `pause`, `cover` (swap to a second cover with other
//! colours, as a new song would), `seek=20` (jump to 20 seconds in), `song`
//! (another title, from the start), `title=`, `artist=`, `album=` and
//! `length=` (in seconds; to pass for a real song) or a number of seconds to
//! wait. Unless told otherwise the player says its song is a minute long; it
//! reports where in it it is.
//! `0.03 play 20 cover 10 pause 5 play 10` is a typical run; it exits at the end.
//! With no steps it plays for 30 s.

#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    use std::time::{Duration, Instant};

    use app_core::palette::from_artwork;
    use windows::core::HSTRING;
    use windows::Foundation::{TimeSpan, Uri};
    use windows::Media::Core::MediaSource;
    use windows::Media::Playback::MediaPlayer;
    use windows::Media::{
        MediaPlaybackStatus, MediaPlaybackType, SystemMediaTransportControlsTimelineProperties,
    };
    use windows::Storage::StorageFile;
    use windows::Storage::Streams::RandomAccessStreamReference;
    use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

    let mut args = std::env::args().skip(1);
    let volume: f64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(0.03);
    let mut steps: Vec<String> = args.collect();
    if steps.is_empty() {
        steps = vec!["play".into(), "30".into()];
    }

    let dir = std::env::temp_dir().join("app-name-test-player");
    std::fs::create_dir_all(&dir).expect("could not make a folder for the test files");
    let wav = dir.join("click-track.wav");
    std::fs::write(&wav, click_track()).expect("could not write the click track");
    // Mostly blue with a pink band, then mostly green with a yellow band.
    let covers = [cover([20, 60, 220], [230, 40, 140]), cover([30, 190, 70], [235, 200, 30])];
    let mut thumbnails = Vec::new();
    for (index, bytes) in covers.iter().enumerate() {
        let png = dir.join(format!("cover-{index}.png"));
        std::fs::write(&png, bytes).expect("could not write a cover");
        println!("cover {index} colours: {:?}", from_artwork(Some(bytes)));
        thumbnails.push(png);
    }

    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    let uri = format!("file:///{}", wav.to_string_lossy().replace('\\', "/"));
    let source = MediaSource::CreateFromUri(&Uri::CreateUri(&HSTRING::from(uri))?)?;

    let player = MediaPlayer::new()?;
    player.SetVolume(volume)?;
    player.SetIsLoopingEnabled(true)?;
    player.SetSource(&source)?;

    // The player would describe itself to Windows, but only once per song.
    // Doing it by hand lets the cover change in the middle of one.
    player.CommandManager()?.SetIsEnabled(false)?;
    let controls = player.SystemMediaTransportControls()?;
    controls.SetIsEnabled(true)?;
    controls.SetIsPlayEnabled(true)?;
    controls.SetIsPauseEnabled(true)?;
    let shown = controls.DisplayUpdater()?;
    shown.SetType(MediaPlaybackType::Music)?;
    shown.MusicProperties()?.SetTitle(&HSTRING::from("Click track"))?;
    shown.MusicProperties()?.SetArtist(&HSTRING::from("Test player"))?;
    let thumbnail = |index: usize| -> windows::core::Result<RandomAccessStreamReference> {
        let path = HSTRING::from(thumbnails[index].as_os_str());
        RandomAccessStreamReference::CreateFromFile(&StorageFile::GetFileFromPathAsync(&path)?.join()?)
    };
    shown.SetThumbnail(&thumbnail(0)?)?;
    shown.Update()?;
    controls.SetPlaybackStatus(MediaPlaybackStatus::Paused)?;

    // The click track is four seconds on a loop, but the player tells Windows
    // it is a song of a minute and says where in it it is, the way real
    // players do: on play, on pause and after a jump.
    let ticks = |seconds: f64| TimeSpan { Duration: (seconds * 10_000_000.0) as i64 };
    let report = |position: f64, length: f64| -> windows::core::Result<()> {
        let timeline = SystemMediaTransportControlsTimelineProperties::new()?;
        timeline.SetStartTime(ticks(0.0))?;
        timeline.SetMinSeekTime(ticks(0.0))?;
        timeline.SetEndTime(ticks(length))?;
        timeline.SetMaxSeekTime(ticks(length))?;
        timeline.SetPosition(ticks(position.min(length)))?;
        controls.UpdateTimelineProperties(&timeline)
    };
    // Where the song was when it last started or stopped, and when it started.
    let mut position = 0.0;
    let mut started: Option<Instant> = None;
    let mut length = SONG_SECONDS;
    let now_at = |position: f64, started: Option<Instant>| {
        position + started.map_or(0.0, |at| at.elapsed().as_secs_f64())
    };
    report(position, length)?;

    let mut showing = 0;
    for step in &steps {
        // The time of day in milliseconds, so a check can tell where the song was.
        let unix_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        println!("{step} @{unix_ms}");
        match step.as_str() {
            "play" => {
                player.Play()?;
                controls.SetPlaybackStatus(MediaPlaybackStatus::Playing)?;
                if started.is_none() {
                    started = Some(Instant::now());
                }
                report(position, length)?;
            }
            "pause" => {
                player.Pause()?;
                controls.SetPlaybackStatus(MediaPlaybackStatus::Paused)?;
                position = now_at(position, started.take());
                report(position, length)?;
            }
            // Another song: a new title, from the start.
            "song" => {
                position = 0.0;
                started = started.map(|_| Instant::now());
                shown.MusicProperties()?.SetTitle(&HSTRING::from("Second click track"))?;
                shown.Update()?;
                report(position, length)?;
            }
            // Pretend to be a real song, to check that its lyrics are found.
            named if ["title=", "artist=", "album=", "length="].iter().any(|p| named.starts_with(p)) => {
                let (name, value) = named.split_once('=').unwrap_or((named, ""));
                let details = shown.MusicProperties()?;
                match name {
                    "title" => details.SetTitle(&HSTRING::from(value))?,
                    "artist" => details.SetArtist(&HSTRING::from(value))?,
                    "album" => details.SetAlbumTitle(&HSTRING::from(value))?,
                    _ => length = value.parse().unwrap_or(length),
                }
                shown.Update()?;
                report(now_at(position, started), length)?;
            }
            jump if jump.starts_with("seek=") => match jump["seek=".len()..].parse::<f64>() {
                Ok(to) => {
                    position = to;
                    started = started.map(|_| Instant::now());
                    report(position, length)?;
                }
                Err(_) => eprintln!("not a step: {step}"),
            },
            "cover" => {
                showing = 1 - showing;
                shown.SetThumbnail(&thumbnail(showing)?)?;
                shown.Update()?;
            }
            seconds => match seconds.parse::<f64>() {
                Ok(seconds) => std::thread::sleep(Duration::from_secs_f64(seconds)),
                Err(_) => eprintln!("not a step: {step}"),
            },
        }
    }
    player.Pause()?;
    player.Close()?;
    Ok(())
}

/// How long the player says its song is unless told otherwise.
#[cfg(windows)]
const SONG_SECONDS: f64 = 60.0;

/// Four seconds of a quiet hum with a kick drum every half second, as a WAV file.
#[cfg(windows)]
fn click_track() -> Vec<u8> {
    use std::f32::consts::TAU;

    const RATE: u32 = 48_000;
    const SECONDS: u32 = 4;
    const BEAT: u32 = RATE / 2;

    let mut samples = Vec::with_capacity((RATE * SECONDS) as usize);
    for n in 0..RATE * SECONDS {
        let t = n as f32 / RATE as f32;
        let hum = 0.06 * (TAU * 220.0 * t).sin();
        let since_beat = (n % BEAT) as f32 / RATE as f32;
        let kick = if since_beat < 0.2 {
            let pitch = 50.0 + 80.0 * (-since_beat / 0.03).exp();
            0.85 * (TAU * pitch * since_beat).sin() * (-since_beat / 0.06).exp()
        } else {
            0.0
        };
        samples.push(((hum + kick).clamp(-1.0, 1.0) * i16::MAX as f32) as i16);
    }

    let data_bytes = samples.len() as u32 * 2;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // plain samples
    wav.extend_from_slice(&1u16.to_le_bytes()); // one channel
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for sample in samples {
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    wav
}

/// A cover that is mostly one colour with a band of another, as a PNG file.
#[cfg(windows)]
fn cover(main: [u8; 3], band: [u8; 3]) -> Vec<u8> {
    use image::{ImageBuffer, ImageEncoder, Rgb, RgbImage};

    let img: RgbImage = ImageBuffer::from_fn(64, 64, |x, _| {
        if x < 40 {
            Rgb(main)
        } else {
            Rgb(band)
        }
    });
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(img.as_raw(), 64, 64, image::ExtendedColorType::Rgb8)
        .expect("could not make the cover");
    out
}

#[cfg(not(windows))]
fn main() {}
