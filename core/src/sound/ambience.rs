//! Ambience's impulse: what Equalizer APO convolves the sound with. The dry
//! sound at full, then a short tail of noise falling 60 dB over 0.35 s,
//! carrying the effect's level of energy. Each side has its own noise, the
//! same every time, so the file only changes with the level or the rate.

/// How long the tail lasts.
const SECONDS: f64 = 0.35;
/// How far it falls over that time.
const DECAY_DB: f64 = -60.0;
const SEED_LEFT: u32 = 0x9E37_79B9;
const SEED_RIGHT: u32 = 0x85EB_CA6B;
const LOWEST_RATE: u32 = 8000;
const HIGHEST_RATE: u32 = 768_000;

/// The impulse for Ambience at `level` (0 to 100), left and right.
pub fn impulse(level: u8, sample_rate: u32) -> [Vec<f32>; 2] {
    let rate = sample_rate.clamp(LOWEST_RATE, HIGHEST_RATE);
    let frames = (f64::from(rate) * SECONDS).round() as usize;
    let wet = (f64::from(level.min(100)) / 100.0 * super::AMBIENCE_MAX_WET * 10_000.0).round() / 10_000.0;
    [SEED_LEFT, SEED_RIGHT].map(|seed| {
        let mut side = vec![0.0_f32; frames];
        side[0] = 1.0;
        if wet > 0.0 {
            tail(&mut side, rate, wet, seed);
        }
        side
    })
}

fn tail(side: &mut [f32], rate: u32, wet: f64, seed: u32) {
    let per_second = DECAY_DB / 20.0 / SECONDS;
    let mut state = seed;
    let mut noise = vec![0.0_f64; side.len()];
    let mut energy = 0.0;
    for (index, value) in noise.iter_mut().enumerate().skip(1) {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let uniform = f64::from(state) / 2_147_483_648.0 - 1.0;
        *value = uniform * 10_f64.powf(per_second * index as f64 / f64::from(rate));
        energy += *value * *value;
    }
    let scale = if energy > 0.0 { wet / energy.sqrt() } else { 0.0 };
    for (out, value) in side.iter_mut().zip(&noise).skip(1) {
        *out = (value * scale) as f32;
    }
}

/// The impulse as a 32-bit float stereo WAV file.
pub fn wav(level: u8, sample_rate: u32) -> Vec<u8> {
    let rate = sample_rate.clamp(LOWEST_RATE, HIGHEST_RATE);
    let [left, right] = impulse(level, rate);
    let frames = left.len();
    let data = frames * 2 * 4;
    let mut bytes = Vec::with_capacity(58 + data);
    let u16le = |bytes: &mut Vec<u8>, value: u16| bytes.extend_from_slice(&value.to_le_bytes());
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&((4 + (8 + 18) + (8 + 4) + (8 + data)) as u32).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&18_u32.to_le_bytes());
    u16le(&mut bytes, 3); // IEEE float
    u16le(&mut bytes, 2);
    bytes.extend_from_slice(&rate.to_le_bytes());
    bytes.extend_from_slice(&(rate * 2 * 4).to_le_bytes());
    u16le(&mut bytes, 8);
    u16le(&mut bytes, 32);
    u16le(&mut bytes, 0);
    bytes.extend_from_slice(b"fact");
    bytes.extend_from_slice(&4_u32.to_le_bytes());
    bytes.extend_from_slice(&(frames as u32).to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&(data as u32).to_le_bytes());
    for (l, r) in left.iter().zip(&right) {
        bytes.extend_from_slice(&l.to_le_bytes());
        bytes.extend_from_slice(&r.to_le_bytes());
    }
    bytes
}
