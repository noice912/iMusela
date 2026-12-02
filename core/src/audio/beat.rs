//! Beat detection: pure arithmetic on samples, no operating-system calls.

use std::collections::VecDeque;

use super::{BeatFrame, FRAMES_PER_SECOND};

/// Frames of history a new frame's energy is compared against (about 0.7 s).
const HISTORY_FRAMES: usize = 43;
/// A beat must be this many times louder than the recent average.
const ONSET_RATIO: f32 = 1.6;
/// Energy below this never counts as a beat (an RMS of 0.001).
const ONSET_FLOOR: f32 = 1e-6;
/// Frames that must pass between two beats (150 ms).
const REFRACTORY_FRAMES: u32 = 9;
/// How much of the loudness reference survives each frame; it halves in about 3 s.
const PEAK_DECAY: f32 = 0.996;
/// The loudness reference never drops below this, so near-silence stays dim.
const PEAK_FLOOR: f32 = 0.02;
/// RMS below this is silence.
const SILENCE: f32 = 1e-4;

/// Turns a stream of mono samples into sixty `BeatFrame`s per second of audio.
pub struct BeatDetector {
    sample_rate: u64,
    samples_seen: u64,
    frames_emitted: u64,
    sum_squares: f64,
    frame_samples: u32,
    peak: f32,
    history: VecDeque<f32>,
    frames_since_onset: u32,
}

impl BeatDetector {
    pub fn new(sample_rate: u32) -> Self {
        BeatDetector {
            sample_rate: sample_rate.max(1) as u64,
            samples_seen: 0,
            frames_emitted: 0,
            sum_squares: 0.0,
            frame_samples: 0,
            peak: PEAK_FLOOR,
            history: VecDeque::with_capacity(HISTORY_FRAMES),
            frames_since_onset: REFRACTORY_FRAMES,
        }
    }

    /// Feeds samples in and returns every frame they complete. The result does
    /// not depend on how the samples are split across calls.
    pub fn push(&mut self, samples: &[f32]) -> Vec<BeatFrame> {
        let mut frames = Vec::new();
        for &sample in samples {
            // Broken input counts as silence; anything beyond full scale is clipped.
            let s = if sample.is_finite() { sample.clamp(-1.0, 1.0) } else { 0.0 };
            self.sum_squares += (s * s) as f64;
            self.frame_samples += 1;
            self.samples_seen += 1;
            if self.samples_seen >= self.next_boundary() {
                frames.push(self.finish_frame());
            }
        }
        frames
    }

    /// The sample count at which the current frame ends. Rounding per frame
    /// keeps exactly sixty frames a second at rates sixty does not divide.
    fn next_boundary(&self) -> u64 {
        let fps = FRAMES_PER_SECOND as u64;
        ((self.frames_emitted + 1) * self.sample_rate + fps / 2) / fps
    }

    fn finish_frame(&mut self) -> BeatFrame {
        let energy = (self.sum_squares / self.frame_samples.max(1) as f64) as f32;
        let rms = energy.sqrt();
        self.sum_squares = 0.0;
        self.frame_samples = 0;
        self.frames_emitted += 1;

        self.peak = (self.peak * PEAK_DECAY).max(rms).max(PEAK_FLOOR);
        let level = if rms < SILENCE { 0.0 } else { (rms / self.peak).min(1.0) };

        let average = if self.history.is_empty() {
            0.0
        } else {
            self.history.iter().sum::<f32>() / self.history.len() as f32
        };
        let onset = self.frames_since_onset >= REFRACTORY_FRAMES
            && energy > ONSET_FLOOR
            && energy > ONSET_RATIO * average;
        self.frames_since_onset = if onset { 0 } else { self.frames_since_onset.saturating_add(1) };

        if self.history.len() == HISTORY_FRAMES {
            self.history.pop_front();
        }
        self.history.push_back(energy);

        BeatFrame { level, onset }
    }
}
