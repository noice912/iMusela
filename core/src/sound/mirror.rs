//! Also play on: the music on the chosen speakers or headphones copied to
//! other outputs, each with its own delay and volume. Here are the rules that
//! need no hardware: where the copy plays, the delay line, the volume, and
//! the buffer that keeps two devices' clocks from drifting apart. Ported from
//! RigControl's `MirrorPlanner`, `DelayLine`, `GainStage` and `MirrorBuffer`,
//! with their tests.

use std::time::Duration;

use serde::Serialize;

use super::{AlsoOutput, Output, Sound, MAX_DELAY_MS, MAX_LEVEL};

// ---------------------------------------------------------------- where it plays

/// One output the copy plays on now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub id: String,
    pub name: String,
    pub delay_ms: u16,
    pub volume: u8,
}

/// A ticked output that is not played on now, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skip {
    pub id: String,
    pub name: String,
    pub reason: &'static str,
}

/// What Also play on should do now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MirrorPlan {
    /// The output copied from, while it is connected.
    pub source: Option<String>,
    pub source_name: Option<String>,
    /// The ticked outputs that can be played on, in the order ticked.
    pub routes: Vec<Route>,
    pub skipped: Vec<Skip>,
    /// Things worth knowing that stop nothing.
    pub notes: Vec<String>,
    /// While switched on but not playing: why, in one sentence.
    pub why_not: Option<String>,
}

impl MirrorPlan {
    /// It plays: switched on, the source connected, and somewhere to play.
    pub fn active(&self) -> bool {
        self.source.is_some() && !self.routes.is_empty()
    }
}

const SOURCE_ITSELF: &str = "that's where the music comes from";
const VIRTUAL: &str = "a virtual device: a call or a recording could hear the music";
const NOT_CONNECTED: &str = "not connected";

fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// Why `output` can't have the copy, or None when it can.
pub fn reject_reason(output: &Output, source: Option<&str>) -> Option<&'static str> {
    if source.is_some_and(|source| same(&output.id, source)) {
        Some(SOURCE_ITSELF)
    } else if output.virtual_device {
        Some(VIRTUAL)
    } else {
        None
    }
}

/// The outputs the sheet offers: every real one but the source, by name.
pub fn choices<'a>(outputs: &'a [Output], source: Option<&str>) -> Vec<&'a Output> {
    let mut offered: Vec<&Output> = outputs.iter().filter(|output| reject_reason(output, source).is_none()).collect();
    offered.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.id.cmp(&b.id)));
    offered
}

/// Also play on for `sound` with `outputs` on (the active playback devices)
/// and Equalizer APO set up on `apo_attached`.
pub fn plan(sound: &Sound, outputs: &[Output], apo_attached: &[String]) -> MirrorPlan {
    let source = sound.device.as_deref().and_then(|id| outputs.iter().find(|output| same(&output.id, id)));
    let mut plan = MirrorPlan {
        source: source.map(|output| output.id.clone()),
        source_name: source.map(|output| output.name.clone()),
        ..MirrorPlan::default()
    };
    if !sound.also_on {
        plan.source = None;
        return plan;
    }
    let mut seen: Vec<&str> = Vec::new();
    for wanted in sound.also_outputs.iter().filter(|wanted| wanted.ticked) {
        if wanted.id.trim().is_empty() || seen.iter().any(|id| same(id, &wanted.id)) {
            continue;
        }
        seen.push(&wanted.id);
        let found = outputs.iter().find(|output| same(&output.id, &wanted.id));
        let name = found.map(|output| output.name.clone()).unwrap_or_else(|| {
            if wanted.name.is_empty() { "an output kept from before".to_string() } else { wanted.name.clone() }
        });
        let reason = match found {
            None => Some(NOT_CONNECTED),
            Some(output) => reject_reason(output, sound.device.as_deref()),
        };
        if let Some(reason) = reason {
            plan.skipped.push(Skip { id: wanted.id.clone(), name, reason });
            continue;
        }
        let output = found.expect("checked above");
        if apo_attached.iter().any(|id| same(id, &output.id)) {
            plan.notes.push(format!(
                "Equalizer APO is set up for {name} too. iMusela leaves it flat there: the copy already has your equaliser."
            ));
        }
        plan.routes.push(Route {
            id: output.id.clone(),
            name,
            delay_ms: wanted.delay_ms.min(MAX_DELAY_MS),
            volume: wanted.volume.min(MAX_LEVEL),
        });
    }
    plan.why_not = if sound.device.is_none() {
        Some("Choose the speakers or headphones above first: the copy is taken from them.".into())
    } else if source.is_none() {
        Some("Your speakers or headphones aren't connected. It starts again when they're back.".into())
    } else if plan.routes.is_empty() && plan.skipped.is_empty() {
        Some("Tick an output below.".into())
    } else if plan.routes.is_empty() {
        let skipped: Vec<String> = plan.skipped.iter().map(|skip| format!("\"{}\" ({})", skip.name, skip.reason)).collect();
        Some(format!("Nothing to play on: {}.", skipped.join(", ")))
    } else {
        None
    };
    if source.is_none() {
        plan.source = None;
    }
    plan
}

/// The kept outputs repaired: blank and repeated ids dropped (the first
/// wins), ids and names trimmed, delay and volume brought into range.
pub(super) fn normal_outputs(outputs: &[AlsoOutput]) -> Vec<AlsoOutput> {
    let mut kept: Vec<AlsoOutput> = Vec::new();
    for output in outputs {
        let id = output.id.trim();
        if id.is_empty() || kept.iter().any(|other| same(&other.id, id)) {
            continue;
        }
        kept.push(AlsoOutput {
            id: id.to_string(),
            name: output.name.trim().to_string(),
            ticked: output.ticked,
            delay_ms: output.delay_ms.min(MAX_DELAY_MS),
            volume: output.volume.min(MAX_LEVEL),
        });
    }
    kept
}

// ---------------------------------------------------------------- trying again

/// How long an output that failed `attempts` times before waits: 1 s, then
/// 2, 5, 10, and 30 s from then on.
pub fn backoff(attempts: u32) -> Duration {
    Duration::from_secs(match attempts {
        0 => 1,
        1 => 2,
        2 => 5,
        3 => 10,
        _ => 30,
    })
}

/// The outputs that failed to play, and when each may be tried again.
/// Times are milliseconds on any clock that only goes forward.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Retries {
    /// (id, failures before the last, when it may be tried again)
    failing: Vec<(String, u32, u64)>,
}

impl Retries {
    fn find(&self, id: &str) -> Option<usize> {
        self.failing.iter().position(|(failed, _, _)| same(failed, id))
    }

    /// `id` failed at `now`: it waits longer than it did the time before.
    pub fn failed(&mut self, id: &str, now: u64) {
        match self.find(id) {
            Some(at) => {
                let entry = &mut self.failing[at];
                entry.1 = entry.1.saturating_add(1);
                entry.2 = now + backoff(entry.1).as_millis() as u64;
            }
            None => self.failing.push((id.to_string(), 0, now + backoff(0).as_millis() as u64)),
        }
    }

    /// `id` plays: its failures are forgotten.
    pub fn succeeded(&mut self, id: &str) {
        self.failing.retain(|(failed, _, _)| !same(failed, id));
    }

    pub fn is_failing(&self, id: &str) -> bool {
        self.find(id).is_some()
    }

    pub fn may_try(&self, id: &str, now: u64) -> bool {
        self.find(id).is_none_or(|at| self.failing[at].2 <= now)
    }

    /// The devices changed: every failed output may be tried at once.
    pub fn retry_now(&mut self, now: u64) {
        for entry in &mut self.failing {
            entry.2 = entry.2.min(now);
        }
    }

    /// Forgets the outputs no longer asked for.
    pub fn keep_only(&mut self, ids: &[String]) {
        self.failing.retain(|(failed, _, _)| ids.iter().any(|id| same(id, failed)));
    }

    /// The soonest an output may be tried again.
    pub fn next_try(&self) -> Option<u64> {
        self.failing.iter().map(|(_, _, at)| *at).min()
    }
}

/// How one ticked output is doing, as the sheet says it.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum RouteState {
    Playing,
    /// Asked for and about to start.
    Starting,
    /// It failed, and is tried again in a moment.
    TryingAgain,
    NotConnected,
    /// It can never have the copy (see `reason`).
    CantPlay,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct RouteStatus {
    pub id: String,
    pub name: String,
    pub state: RouteState,
    pub reason: Option<&'static str>,
}

/// Each ticked output's state: the ones `plan` plays on, by whether they are
/// in `playing` or failing in `retries`, then the ones it skips.
pub fn statuses(plan: &MirrorPlan, playing: &[String], retries: &Retries) -> Vec<RouteStatus> {
    let routes = plan.routes.iter().map(|route| {
        let state = if playing.iter().any(|id| same(id, &route.id)) {
            RouteState::Playing
        } else if retries.is_failing(&route.id) {
            RouteState::TryingAgain
        } else {
            RouteState::Starting
        };
        RouteStatus { id: route.id.clone(), name: route.name.clone(), state, reason: None }
    });
    let skipped = plan.skipped.iter().map(|skip| {
        let state = if skip.reason == NOT_CONNECTED { RouteState::NotConnected } else { RouteState::CantPlay };
        let reason = (state == RouteState::CantPlay).then_some(skip.reason);
        RouteStatus { id: skip.id.clone(), name: skip.name.clone(), state, reason }
    });
    routes.chain(skipped).collect()
}

// ---------------------------------------------------------------- the delay

/// Frames for `ms` milliseconds at `rate`, to the nearest frame; anything
/// not above 0 is none.
pub fn frames_for(ms: f64, rate: u32) -> usize {
    if ms.is_finite() && ms > 0.0 && rate > 0 {
        (ms * f64::from(rate) / 1000.0).round() as usize
    } else {
        0
    }
}

/// An exact whole-frame delay for interleaved sound. A delay of 0 leaves it
/// exactly as it was; a change of delay is faded over `crossfade` frames so
/// moving the slider never clicks.
pub struct DelayLine {
    ring: Vec<f32>,
    channels: usize,
    capacity: usize,
    max: usize,
    crossfade: usize,
    write: usize,
    delay: usize,
    from: usize,
    fade_left: usize,
    requested: usize,
}

impl DelayLine {
    pub fn new(channels: usize, max_delay_frames: usize, crossfade_frames: usize, delay_frames: usize) -> DelayLine {
        let channels = channels.max(1);
        let capacity = max_delay_frames + 1;
        let delay = delay_frames.min(max_delay_frames);
        DelayLine {
            ring: vec![0.0; capacity * channels],
            channels,
            capacity,
            max: max_delay_frames,
            crossfade: crossfade_frames,
            write: 0,
            delay,
            from: delay,
            fade_left: 0,
            requested: delay,
        }
    }

    /// The delay asked for, kept to what the line can hold; taken up at the
    /// next `process`.
    pub fn set_delay(&mut self, frames: usize) {
        self.requested = frames.min(self.max);
    }

    pub fn delay_frames(&self) -> usize {
        self.requested
    }

    /// Delays `buffer` in place. A trailing part of a frame is left alone.
    pub fn process(&mut self, buffer: &mut [f32]) {
        let channels = self.channels;
        let frames = buffer.len() / channels;
        if frames == 0 {
            return;
        }
        if self.requested != self.delay && self.fade_left == 0 {
            if self.crossfade == 0 {
                self.delay = self.requested;
            } else {
                self.from = self.delay;
                self.delay = self.requested;
                self.fade_left = self.crossfade;
            }
        }
        let back = |write: usize, by: usize, capacity: usize| (write + capacity - by) % capacity;
        for frame in buffer[..frames * channels].chunks_exact_mut(channels) {
            let slot = self.write * channels;
            self.ring[slot..slot + channels].copy_from_slice(frame);
            if self.fade_left > 0 {
                let t = (self.crossfade - self.fade_left + 1) as f32 / self.crossfade as f32;
                let from = back(self.write, self.from, self.capacity) * channels;
                let to = back(self.write, self.delay, self.capacity) * channels;
                for (channel, sample) in frame.iter_mut().enumerate() {
                    *sample = self.ring[from + channel] * (1.0 - t) + self.ring[to + channel] * t;
                }
                self.fade_left -= 1;
            } else if self.delay != 0 {
                let tap = back(self.write, self.delay, self.capacity) * channels;
                frame.copy_from_slice(&self.ring[tap..tap + channels]);
            }
            self.write = if self.write + 1 == self.capacity { 0 } else { self.write + 1 };
        }
    }
}

// ---------------------------------------------------------------- the volume

/// A volume from nothing to full, never a boost. Full leaves the sound
/// exactly as it was; a change is ramped across one block so it never clicks.
pub struct GainStage {
    channels: usize,
    target: f32,
    current: f32,
}

impl GainStage {
    pub fn new(channels: usize, gain: f32) -> GainStage {
        let gain = clamp_gain(gain);
        GainStage { channels: channels.max(1), target: gain, current: gain }
    }

    /// 0 to 100 percent as 0 to 1; 50 is exactly half.
    pub fn from_percent(percent: u8) -> f32 {
        f32::from(percent.min(MAX_LEVEL)) / 100.0
    }

    pub fn gain(&self) -> f32 {
        self.target
    }

    pub fn set_gain(&mut self, gain: f32) {
        self.target = clamp_gain(gain);
    }

    pub fn process(&mut self, buffer: &mut [f32]) {
        let channels = self.channels;
        let frames = buffer.len() / channels;
        if frames == 0 {
            return;
        }
        let samples = &mut buffer[..frames * channels];
        let target = self.target;
        if self.current == target {
            if target == 1.0 {
                return;
            }
            if target == 0.0 {
                samples.fill(0.0);
                return;
            }
            for sample in samples {
                *sample *= target;
            }
            return;
        }
        let step = (target - self.current) / frames as f32;
        for (index, frame) in samples.chunks_exact_mut(channels).enumerate() {
            let gain = if index == frames - 1 { target } else { self.current + step * (index + 1) as f32 };
            for sample in frame {
                *sample *= gain;
            }
        }
        self.current = target;
    }
}

fn clamp_gain(gain: f32) -> f32 {
    if gain.is_nan() {
        0.0
    } else {
        gain.clamp(0.0, 1.0)
    }
}

// ---------------------------------------------------------------- the drift

/// What the buffer should do before the next block is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriftAction {
    None,
    /// Skip a frame: the source's clock runs faster than the output's.
    Drop,
    /// Repeat a frame: the source's clock runs slower.
    Duplicate,
    /// Cut straight back to the cushion: far too much is waiting.
    Trim,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriftDecision {
    pub action: DriftAction,
    pub frames: usize,
}

const NONE: DriftDecision = DriftDecision { action: DriftAction::None, frames: 0 };
const DROP: DriftDecision = DriftDecision { action: DriftAction::Drop, frames: 1 };
const DUPLICATE: DriftDecision = DriftDecision { action: DriftAction::Duplicate, frames: 1 };

/// The correction for one block, from the average fill and the fill now.
/// A correction under way carries on until the average crosses the cushion.
pub fn decide(
    smoothed: f64,
    fill: usize,
    setpoint: usize,
    tolerance: usize,
    hard_limit: usize,
    ongoing: DriftAction,
) -> DriftDecision {
    if fill > setpoint + hard_limit {
        return DriftDecision { action: DriftAction::Trim, frames: fill - setpoint };
    }
    let error = smoothed - setpoint as f64;
    let tolerance = tolerance as f64;
    match ongoing {
        DriftAction::Drop => return if error > 0.0 { DROP } else { NONE },
        DriftAction::Duplicate => return if error < 0.0 { DUPLICATE } else { NONE },
        _ => {}
    }
    if error > tolerance {
        DROP
    } else if error < -tolerance {
        DUPLICATE
    } else {
        NONE
    }
}

/// How much each new fill counts in the average.
const SMOOTHING: f64 = 0.05;

/// `decide`, block after block, with the average fill and the correction
/// under way kept.
pub struct DriftController {
    setpoint: usize,
    tolerance: usize,
    hard_limit: usize,
    smoothed: f64,
    ongoing: DriftAction,
}

impl DriftController {
    pub fn new(setpoint: usize, tolerance: usize, hard_limit: usize) -> DriftController {
        DriftController { setpoint, tolerance, hard_limit, smoothed: setpoint as f64, ongoing: DriftAction::None }
    }

    /// Starts again from `fill`, with no correction under way.
    pub fn reset(&mut self, fill: usize) {
        self.smoothed = fill as f64;
        self.ongoing = DriftAction::None;
    }

    pub fn update(&mut self, fill: usize) -> DriftDecision {
        self.smoothed += SMOOTHING * (fill as f64 - self.smoothed);
        let decision = decide(self.smoothed, fill, self.setpoint, self.tolerance, self.hard_limit, self.ongoing);
        match decision.action {
            DriftAction::Trim => {
                self.smoothed = self.setpoint as f64;
                self.ongoing = DriftAction::None;
            }
            action => self.ongoing = action,
        }
        decision
    }
}

// ---------------------------------------------------------------- the buffer

/// A buffer's sizes, in frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferOptions {
    /// The cushion it is kept at, and fills to before it plays.
    pub setpoint: usize,
    /// How far the average may wander before a correction starts.
    pub tolerance: usize,
    /// How far above the cushion it may ever get before it is cut back.
    pub hard_limit: usize,
    /// The most it ever holds; older sound goes beyond it.
    pub capacity: usize,
    /// The fade at a gap and after filling, so neither clicks.
    pub fade: usize,
}

impl BufferOptions {
    pub fn for_ms(rate: u32, setpoint_ms: f64, tolerance_ms: f64, hard_limit_ms: f64, capacity_ms: f64, fade_ms: f64) -> BufferOptions {
        let frames = |ms: f64| (ms * f64::from(rate) / 1000.0).round() as usize;
        let setpoint = frames(setpoint_ms).max(1);
        let hard_limit = frames(hard_limit_ms);
        BufferOptions {
            setpoint,
            tolerance: frames(tolerance_ms),
            hard_limit,
            capacity: frames(capacity_ms).max(setpoint + hard_limit + 1),
            fade: frames(fade_ms),
        }
    }

    /// Also play on's own: a 40 ms cushion, 10 ms either side, cut back past
    /// 150 ms more, a second at most, 2 ms fades.
    pub fn standard(rate: u32) -> BufferOptions {
        BufferOptions::for_ms(rate, 40.0, 10.0, 150.0, 1000.0, 2.0)
    }
}

/// What a buffer has had to do, counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferStats {
    pub dropped: u64,
    pub duplicated: u64,
    pub trimmed: u64,
    pub overflow: u64,
    pub underruns: u64,
}

/// One output's buffer: the capture writes the source's sound, the output's
/// stream reads it. It fills to its cushion before it plays, gives silence
/// while nothing comes (Windows sends nothing while nothing plays), and keeps
/// near the cushion so the delay never grows over hours.
pub struct MirrorBuffer {
    ring: Vec<f32>,
    channels: usize,
    options: BufferOptions,
    last: Vec<f32>,
    drift: DriftController,
    head: usize,
    count: usize,
    priming: bool,
    has_last: bool,
    fade_in_left: usize,
    stats: BufferStats,
}

impl MirrorBuffer {
    pub fn new(channels: usize, options: BufferOptions) -> MirrorBuffer {
        let channels = channels.max(1);
        let options = BufferOptions {
            setpoint: options.setpoint.max(1),
            capacity: options.capacity.max(options.setpoint.max(1) + 1),
            ..options
        };
        MirrorBuffer {
            ring: vec![0.0; options.capacity * channels],
            channels,
            options,
            last: vec![0.0; channels],
            drift: DriftController::new(options.setpoint, options.tolerance, options.hard_limit),
            head: 0,
            count: 0,
            priming: true,
            has_last: false,
            fade_in_left: 0,
            stats: BufferStats::default(),
        }
    }

    pub fn options(&self) -> BufferOptions {
        self.options
    }

    pub fn buffered_frames(&self) -> usize {
        self.count
    }

    /// Silent while it fills: at the start and after running dry.
    pub fn is_priming(&self) -> bool {
        self.priming
    }

    pub fn stats(&self) -> BufferStats {
        self.stats
    }

    /// Adds whole frames (a trailing part of one is let be); past the
    /// capacity the oldest go.
    pub fn write(&mut self, samples: &[f32]) {
        let channels = self.channels;
        let capacity = self.options.capacity;
        let mut frames = samples.len() / channels;
        if frames == 0 {
            return;
        }
        let mut samples = &samples[..frames * channels];
        if frames > capacity {
            let skip = frames - capacity;
            self.stats.overflow += skip as u64;
            samples = &samples[skip * channels..];
            frames = capacity;
        }
        let excess = (self.count + frames).saturating_sub(capacity);
        if excess > 0 {
            self.discard(excess);
            self.stats.overflow += excess as u64;
        }
        let tail = (self.head + self.count) % capacity;
        let first = frames.min(capacity - tail);
        self.ring[tail * channels..(tail + first) * channels].copy_from_slice(&samples[..first * channels]);
        if first < frames {
            self.ring[..(frames - first) * channels].copy_from_slice(&samples[first * channels..]);
        }
        self.count += frames;
    }

    /// Fills `destination` whole: the sound waiting (corrected for drift this
    /// block), or silence while filling or after running dry. A trailing part
    /// of a frame is silence.
    pub fn read(&mut self, destination: &mut [f32]) {
        let channels = self.channels;
        let frames = destination.len() / channels;
        destination[frames * channels..].fill(0.0);
        if frames == 0 {
            return;
        }
        if self.priming {
            if self.count < self.options.setpoint.max(frames) {
                destination[..frames * channels].fill(0.0);
                return;
            }
            self.priming = false;
            self.drift.reset(self.count);
            self.fade_in_left = self.options.fade;
        } else {
            let decision = self.drift.update(self.count);
            match decision.action {
                DriftAction::Trim => {
                    let trim = decision.frames.min(self.count);
                    self.discard(trim);
                    self.stats.trimmed += trim as u64;
                }
                DriftAction::Drop if self.count > frames => {
                    self.discard(1);
                    self.stats.dropped += 1;
                }
                DriftAction::Duplicate if self.has_last => {
                    destination[..channels].copy_from_slice(&self.last);
                    self.stats.duplicated += 1;
                    self.read_frames(destination, 1, frames);
                    return;
                }
                _ => {}
            }
        }
        self.read_frames(destination, 0, frames);
    }

    /// Forgets everything and fills again.
    pub fn clear(&mut self) {
        self.head = 0;
        self.count = 0;
        self.priming = true;
        self.has_last = false;
        self.fade_in_left = 0;
    }

    /// Frames `start..frames` of the block from the ring; on running dry, a
    /// fade out, silence, and filling again.
    fn read_frames(&mut self, destination: &mut [f32], start: usize, frames: usize) {
        let channels = self.channels;
        let capacity = self.options.capacity;
        let need = frames - start;
        let take = need.min(self.count);
        let first = take.min(capacity - self.head);
        destination[start * channels..(start + first) * channels]
            .copy_from_slice(&self.ring[self.head * channels..(self.head + first) * channels]);
        if first < take {
            destination[(start + first) * channels..(start + take) * channels]
                .copy_from_slice(&self.ring[..(take - first) * channels]);
        }
        self.head = (self.head + take) % capacity;
        self.count -= take;
        let real = start + take;

        if self.fade_in_left > 0 && real > 0 {
            let fade = self.options.fade;
            let done = fade - self.fade_in_left;
            let n = self.fade_in_left.min(real);
            for frame in 0..n {
                let gain = (done + frame + 1) as f32 / (fade + 1) as f32;
                for sample in &mut destination[frame * channels..(frame + 1) * channels] {
                    *sample *= gain;
                }
            }
            self.fade_in_left -= n;
        }

        if take < need {
            let fade = self.options.fade.min(real);
            for step in 0..fade {
                let gain = (fade - step) as f32 / (fade + 1) as f32;
                let frame = real - fade + step;
                for sample in &mut destination[frame * channels..(frame + 1) * channels] {
                    *sample *= gain;
                }
            }
            destination[real * channels..frames * channels].fill(0.0);
            self.priming = true;
            self.has_last = false;
            self.fade_in_left = 0;
            self.stats.underruns += 1;
            return;
        }
        self.last.copy_from_slice(&destination[(frames - 1) * channels..frames * channels]);
        self.has_last = true;
    }

    fn discard(&mut self, frames: usize) {
        let frames = frames.min(self.count);
        self.head = (self.head + frames) % self.options.capacity;
        self.count -= frames;
    }
}
