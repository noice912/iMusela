use app_core::audio::{exe_name_for, BeatDetector, BeatFrame};
use app_core::media::SourceApp;

const RATE: u32 = 48_000;

fn silence(seconds: f32) -> Vec<f32> {
    vec![0.0; (seconds * RATE as f32) as usize]
}

fn tone(seconds: f32, hz: f32, amplitude: f32) -> Vec<f32> {
    (0..(seconds * RATE as f32) as usize)
        .map(|i| amplitude * (2.0 * std::f32::consts::PI * hz * i as f32 / RATE as f32).sin())
        .collect()
}

/// A click track: a 10 ms burst at each of `times` (seconds), silence between.
fn clicks(seconds: f32, times: &[f32]) -> Vec<f32> {
    let mut out = silence(seconds);
    let length = RATE as usize / 100;
    for &t in times {
        let start = (t * RATE as f32) as usize;
        for i in 0..length {
            let fade = 1.0 - i as f32 / length as f32;
            out[start + i] =
                0.8 * fade * (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / RATE as f32).sin();
        }
    }
    out
}

fn onset_times(frames: &[BeatFrame]) -> Vec<f32> {
    frames
        .iter()
        .enumerate()
        .filter(|(_, f)| f.onset)
        .map(|(i, _)| i as f32 / 60.0)
        .collect()
}

#[test]
fn silence_gives_zero_level_and_no_onsets() {
    let frames = BeatDetector::new(RATE).push(&silence(2.0));
    assert_eq!(frames.len(), 120);
    assert!(frames.iter().all(|f| f.level == 0.0 && !f.onset));
}

#[test]
fn click_track_at_120_bpm_gives_one_onset_per_click_within_30_ms() {
    // 120 BPM is a click every half second. The 7 ms offset keeps clicks off the frame grid.
    let times: Vec<f32> = (0..8).map(|n| 0.507 + 0.5 * n as f32).collect();
    let frames = BeatDetector::new(RATE).push(&clicks(5.0, &times));
    let onsets = onset_times(&frames);
    assert_eq!(onsets.len(), times.len(), "onsets at {onsets:?}");
    for (onset, click) in onsets.iter().zip(&times) {
        assert!((onset - click).abs() <= 0.030, "onset {onset} for click {click}");
    }
}

#[test]
fn steady_tone_gives_no_onsets_after_the_first() {
    let frames = BeatDetector::new(RATE).push(&tone(3.0, 440.0, 0.5));
    let onsets = onset_times(&frames);
    assert!(onsets.len() <= 1, "onsets at {onsets:?}");
    assert!(onsets.iter().all(|&t| t < 0.05), "onsets at {onsets:?}");
}

#[test]
fn level_stays_between_zero_and_one_for_clipped_and_broken_input() {
    let mut samples = tone(1.0, 220.0, 5.0); // far beyond full scale
    samples.extend([f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -9.0, 9.0].repeat(2000));
    let frames = BeatDetector::new(RATE).push(&samples);
    assert!(!frames.is_empty());
    for f in &frames {
        assert!((0.0..=1.0).contains(&f.level), "level {}", f.level);
    }
}

#[test]
fn sixty_frames_a_second_at_any_sample_rate() {
    for rate in [22_050u32, 44_100, 48_000, 96_000] {
        let frames = BeatDetector::new(rate).push(&vec![0.1; rate as usize * 2]);
        assert_eq!(frames.len(), 120, "at {rate} Hz");
    }
}

#[test]
fn chunk_size_does_not_change_the_result() {
    let samples = clicks(3.0, &[0.4, 0.9, 1.4, 1.9, 2.4]);
    let whole = BeatDetector::new(RATE).push(&samples);
    let mut detector = BeatDetector::new(RATE);
    let mut pieces = Vec::new();
    for chunk in samples.chunks(441) {
        pieces.extend(detector.push(chunk));
    }
    assert_eq!(whole, pieces);
}

#[test]
fn louder_music_reads_as_a_higher_level() {
    let mut samples = tone(1.0, 220.0, 0.5);
    samples.extend(tone(1.0, 220.0, 0.1));
    let frames = BeatDetector::new(RATE).push(&samples);
    assert!(
        frames[30].level > frames[110].level + 0.3,
        "{} vs {}",
        frames[30].level,
        frames[110].level
    );
}

#[test]
fn exe_names_for_known_sources() {
    let exe = |app: SourceApp, id: &str| exe_name_for(&app, id);
    assert_eq!(exe(SourceApp::Spotify, "Spotify.exe").as_deref(), Some("Spotify.exe"));
    assert_eq!(
        exe(SourceApp::AppleMusic, "AppleInc.AppleMusicWin_x!App").as_deref(),
        Some("AppleMusic.exe")
    );
    assert_eq!(exe(SourceApp::Browser("Chrome".into()), "Chrome").as_deref(), Some("chrome.exe"));
    assert_eq!(exe(SourceApp::Browser("Edge".into()), "MSEdge").as_deref(), Some("msedge.exe"));
    let path = r"C:\Apps\foobar2000.exe";
    assert_eq!(exe(SourceApp::Other(path.into()), path).as_deref(), Some("foobar2000.exe"));
    let store = "Some.Store.App_abc!App";
    assert_eq!(exe(SourceApp::Other(store.into()), store), None);
}
