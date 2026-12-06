//! Windows audio capture (loopback). The only file in `audio` that calls the
//! operating system.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use wasapi::{
    AudioCaptureClient, AudioClient, DeviceEnumerator, Direction, Handle, SampleType, StreamMode,
    WaveFormat,
};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};

use super::{exe_name_for, AudioTap};
use crate::media::Session;

/// Windows converts whatever the app plays to this, so the rate is always the same.
const SAMPLE_RATE: u32 = 48_000;
const CHANNELS: usize = 2;
const BYTES_PER_FRAME: usize = CHANNELS * 4;
/// How long the capture thread waits for audio before checking whether to stop.
const WAIT_MS: u32 = 200;

struct Running {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

/// Captures what one app plays, or the whole system's output as a fallback.
#[derive(Default)]
pub struct WindowsAudioTap {
    running: Mutex<Option<Running>>,
}

impl WindowsAudioTap {
    pub fn new() -> Self {
        Self::default()
    }
}

impl AudioTap for WindowsAudioTap {
    fn process_for(&self, session: &Session) -> Option<u32> {
        find_root_process(&exe_name_for(&session.app, &session.id)?)
    }

    fn start(&self, process_id: Option<u32>, tx: Sender<Vec<f32>>) -> Result<u32, String> {
        self.stop();
        let stop = Arc::new(AtomicBool::new(false));
        let (ready_tx, ready_rx) = mpsc::channel();
        let flag = stop.clone();
        let thread = std::thread::Builder::new()
            .name("audio-tap".into())
            .spawn(move || capture(process_id, tx, flag, ready_tx))
            .map_err(|e| e.to_string())?;
        match ready_rx.recv() {
            Ok(Ok(())) => {
                *self.running.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(Running { stop, thread });
                Ok(SAMPLE_RATE)
            }
            Ok(Err(error)) => {
                let _ = thread.join();
                Err(error)
            }
            Err(_) => Err("the audio capture thread ended before it started".into()),
        }
    }

    fn stop(&self) {
        let running = self.running.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(running) = running {
            running.stop.store(true, Ordering::Relaxed);
            let _ = running.thread.join();
        }
    }
}

impl Drop for WindowsAudioTap {
    fn drop(&mut self) {
        self.stop();
    }
}

struct Stream {
    client: AudioClient,
    event: Handle,
    capture: AudioCaptureClient,
}

/// Runs on its own thread until told to stop or until nobody is listening.
fn capture(
    process_id: Option<u32>,
    tx: Sender<Vec<f32>>,
    stop: Arc<AtomicBool>,
    ready: Sender<Result<(), String>>,
) {
    let _ = wasapi::initialize_mta();
    let stream = match open(process_id) {
        Ok(stream) => {
            let _ = ready.send(Ok(()));
            stream
        }
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };

    let mut bytes: VecDeque<u8> = VecDeque::new();
    while !stop.load(Ordering::Relaxed) {
        // A timeout only means nothing is playing right now.
        if stream.event.wait_for_event(WAIT_MS).is_err() {
            continue;
        }
        while let Ok(Some(frames)) = stream.capture.get_next_packet_size() {
            if frames == 0 || stream.capture.read_from_device_to_deque(&mut bytes).is_err() {
                break;
            }
        }
        let samples = drain_mono(&mut bytes);
        if !samples.is_empty() && tx.send(samples).is_err() {
            break;
        }
    }
    let _ = stream.client.stop_stream();
}

/// Takes every whole stereo float frame out of `bytes` and averages it to mono.
fn drain_mono(bytes: &mut VecDeque<u8>) -> Vec<f32> {
    let frames = bytes.len() / BYTES_PER_FRAME;
    let mut samples = Vec::with_capacity(frames);
    for _ in 0..frames {
        let mut sum = 0.0;
        for _ in 0..CHANNELS {
            let raw: [u8; 4] = std::array::from_fn(|_| bytes.pop_front().unwrap_or(0));
            sum += f32::from_le_bytes(raw);
        }
        samples.push(sum / CHANNELS as f32);
    }
    samples
}

fn open(process_id: Option<u32>) -> Result<Stream, String> {
    if let Some(pid) = process_id {
        let alone = AudioClient::new_application_loopback_client(pid, true)
            .map_err(|e| e.to_string())
            .and_then(start_stream);
        match alone {
            Ok(stream) => return Ok(stream),
            Err(error) => eprintln!(
                "could not listen to process {pid} alone ({error}); listening to the whole system"
            ),
        }
    }
    // A capture stream on the default output device is a loopback of everything it plays.
    let device = DeviceEnumerator::new()
        .and_then(|devices| devices.get_default_device(Direction::Render))
        .map_err(|e| e.to_string())?;
    start_stream(device.get_iaudioclient().map_err(|e| e.to_string())?)
}

fn start_stream(mut client: AudioClient) -> Result<Stream, String> {
    let format = WaveFormat::new(32, 32, SampleType::Float, SAMPLE_RATE as usize, CHANNELS, None);
    let mode = StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 0 };
    client
        .initialize_client(&format, Direction::Capture, mode, None)
        .map_err(|e| e.to_string())?;
    let event = client.set_get_eventhandle().map_err(|e| e.to_string())?;
    let capture = client.get_audiocaptureclient().map_err(|e| e.to_string())?;
    client.start_stream().map_err(|e| e.to_string())?;
    Ok(Stream { client, event, capture })
}

/// Finds the top process of an app by executable name: the one whose parent is
/// not another copy of itself. Its children (where browsers and Spotify play
/// audio) are captured along with it.
fn find_root_process(exe: &str) -> Option<u32> {
    let matches = processes_named(exe);
    matches
        .iter()
        .find(|(_, parent)| !matches.iter().any(|(pid, _)| pid == parent))
        .or(matches.first())
        .map(|(pid, _)| *pid)
}

/// Every running copy of the program `exe`, as (process id, parent's id).
pub(crate) fn processes_named(exe: &str) -> Vec<(u32, u32)> {
    let mut matches: Vec<(u32, u32)> = Vec::new();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return matches;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more {
            let length = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(0);
            let name = String::from_utf16_lossy(&entry.szExeFile[..length]);
            if name.eq_ignore_ascii_case(exe) {
                matches.push((entry.th32ProcessID, entry.th32ParentProcessID));
            }
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    matches
}
