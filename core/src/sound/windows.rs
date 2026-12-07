//! What Windows says about the speakers and Equalizer APO. Only reads: no
//! setting of Windows or of any device is changed here.

use std::path::PathBuf;

use wasapi::{DeviceEnumerator, Direction};
use windows::core::HSTRING;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    RegCloseKey, RegEnumKeyExW, RegEnumValueW, RegGetValueW, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
    REG_MULTI_SZ, REG_SZ, REG_VALUE_TYPE, RRF_RT_REG_SZ,
};

use super::{apo, is_virtual_name, Output};

const APO_KEY: &str = r"SOFTWARE\EqualizerAPO";
const RENDER_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render";

/// Equalizer APO, when it is installed.
#[derive(Clone, Debug, PartialEq)]
pub struct Apo {
    /// Where its `config.txt` is.
    pub config_dir: PathBuf,
    /// The playback devices it works on (endpoint ids, lower case).
    pub attached: Vec<String>,
}

impl Apo {
    pub fn is_attached(&self, endpoint_id: &str) -> bool {
        let id = endpoint_id.to_ascii_lowercase();
        self.attached.contains(&id)
    }
}

/// Equalizer APO, found in the registry with its config folder there; None
/// when it is not installed.
pub fn find_apo() -> Option<Apo> {
    let install = string_value(APO_KEY, "InstallPath").map(PathBuf::from);
    let config = string_value(APO_KEY, "ConfigPath")
        .map(PathBuf::from)
        .or_else(|| install.as_ref().map(|dir| dir.join("config")))?;
    config.is_dir().then(|| Apo { config_dir: config, attached: attached_devices() })
}

/// A text value under HKLM.
fn string_value(key: &str, name: &str) -> Option<String> {
    let key = HSTRING::from(key);
    let name = HSTRING::from(name);
    let mut size = 0_u32;
    unsafe {
        if RegGetValueW(HKEY_LOCAL_MACHINE, &key, &name, RRF_RT_REG_SZ, None, None, Some(&mut size)) != ERROR_SUCCESS {
            return None;
        }
        let mut buffer = vec![0_u16; (size as usize).div_ceil(2)];
        if RegGetValueW(
            HKEY_LOCAL_MACHINE,
            &key,
            &name,
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        ) != ERROR_SUCCESS
        {
            return None;
        }
        let text = String::from_utf16_lossy(&buffer);
        let text = text.trim_end_matches('\0').trim().trim_matches('"').to_string();
        (!text.is_empty()).then_some(text)
    }
}

/// A key under HKLM, open for reading, closed when dropped.
struct Key(HKEY);

impl Key {
    fn open(path: &str) -> Option<Key> {
        let mut key = HKEY::default();
        let path = HSTRING::from(path);
        unsafe { (RegOpenKeyExW(HKEY_LOCAL_MACHINE, &path, None, KEY_READ, &mut key) == ERROR_SUCCESS).then_some(Key(key)) }
    }

    fn subkeys(&self) -> Vec<String> {
        let mut names = Vec::new();
        for index in 0.. {
            let mut name = [0_u16; 256];
            let mut length = name.len() as u32;
            let found = unsafe {
                RegEnumKeyExW(self.0, index, Some(windows::core::PWSTR(name.as_mut_ptr())), &mut length, None, None, None, None)
            };
            if found != ERROR_SUCCESS {
                break;
            }
            names.push(String::from_utf16_lossy(&name[..length as usize]));
        }
        names
    }

    /// Each text value's name and text (a list's lines joined).
    fn texts(&self) -> Vec<(String, String)> {
        let mut values = Vec::new();
        for index in 0.. {
            let mut name = [0_u16; 512];
            let mut name_length = name.len() as u32;
            let mut kind = 0_u32;
            let mut data = vec![0_u8; 4096];
            let mut data_length = data.len() as u32;
            let found = unsafe {
                RegEnumValueW(
                    self.0,
                    index,
                    Some(windows::core::PWSTR(name.as_mut_ptr())),
                    &mut name_length,
                    None,
                    Some(&mut kind),
                    Some(data.as_mut_ptr()),
                    Some(&mut data_length),
                )
            };
            if found != ERROR_SUCCESS {
                // ERROR_MORE_DATA for one big value: skip it, keep going.
                if found.0 == 234 {
                    continue;
                }
                break;
            }
            let kind = REG_VALUE_TYPE(kind);
            if kind != REG_SZ && kind != REG_MULTI_SZ {
                continue;
            }
            let wide: Vec<u16> =
                data[..data_length as usize].as_chunks::<2>().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
            let text = String::from_utf16_lossy(&wide).replace('\0', "\n");
            values.push((String::from_utf16_lossy(&name[..name_length as usize]), text));
        }
        values
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

/// The playback devices whose effects name Equalizer APO's, as endpoint ids.
fn attached_devices() -> Vec<String> {
    let Some(render) = Key::open(RENDER_KEY) else {
        return Vec::new();
    };
    render
        .subkeys()
        .into_iter()
        .filter(|guid| {
            Key::open(&format!(r"{RENDER_KEY}\{guid}\FxProperties")).is_some_and(|fx| {
                fx.texts().iter().any(|(name, value)| apo::names_equalizer_apo(name, value))
            })
        })
        .filter_map(|guid| apo::device_selector(&guid))
        .map(|guid| format!("{{0.0.0.00000000}}.{guid}"))
        .collect()
}

/// Runs `read` on a thread of its own with COM started there.
fn with_com<T: Send>(read: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let _ = wasapi::initialize_mta();
                read()
            })
            .join()
            .expect("the device list's thread")
    })
}

/// The playback devices that are on now.
pub fn outputs() -> Vec<Output> {
    with_com(|| {
        let Ok(devices) = DeviceEnumerator::new().and_then(|e| e.get_device_collection(Direction::Render)) else {
            return Vec::new();
        };
        let count = devices.get_nbr_devices().unwrap_or(0);
        (0..count)
            .filter_map(|index| {
                let device = devices.get_device_at_index(index).ok()?;
                let id = device.get_id().ok()?.to_ascii_lowercase();
                let name = device.get_friendlyname().unwrap_or_default();
                let format = device.get_iaudioclient().ok()?.get_mixformat().ok()?;
                Some(Output {
                    virtual_device: is_virtual_name(&name),
                    id,
                    name,
                    channels: format.get_nchannels(),
                    rate: format.get_samplespersec(),
                })
            })
            .collect()
    })
}

/// Windows' default playback device now.
pub fn default_output() -> Option<String> {
    with_com(|| {
        DeviceEnumerator::new()
            .and_then(|e| e.get_default_device(Direction::Render))
            .and_then(|device| device.get_id())
            .ok()
            .map(|id| id.to_ascii_lowercase())
    })
}

// ---------------------------------------------------------------- Also play on

/// The capture's buffer: Windows hands over about 10 ms at a time.
const CAPTURE_HNS: i64 = 200_000;
/// Each output's buffer, 30 ms.
const RENDER_HNS: i64 = 300_000;
/// How long a stream waits for Windows before looking at its stop flag.
const WAIT_MS: u32 = 100;
/// How long opening a stream may take before it counts as failed.
const OPEN_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);
/// The fade when an output's delay is moved, so it never clicks.
const DELAY_CROSSFADE_MS: f64 = 10.0;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU8, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::JoinHandle;

use wasapi::{AudioClient, Device, SampleType, StreamMode, WaveFormat};

use super::mirror::{frames_for, BufferOptions, DelayLine, GainStage, MirrorBuffer};
use super::MAX_DELAY_MS;

/// The render device whose endpoint id is `id`, compared without case.
fn find_device(id: &str) -> Result<Device, String> {
    let devices = DeviceEnumerator::new()
        .and_then(|e| e.get_device_collection(Direction::Render))
        .map_err(|e| e.to_string())?;
    let count = devices.get_nbr_devices().map_err(|e| e.to_string())?;
    (0..count)
        .filter_map(|index| devices.get_device_at_index(index).ok())
        .find(|device| device.get_id().is_ok_and(|found| found.eq_ignore_ascii_case(id)))
        .ok_or_else(|| "it isn't connected".to_string())
}

fn float_format(channels: u16, rate: u32) -> WaveFormat {
    WaveFormat::new(32, 32, SampleType::Float, rate as usize, channels as usize, None)
}

/// One output's buffer, as the capture sees it.
struct Sink {
    id: String,
    buffer: Arc<Mutex<MirrorBuffer>>,
}

/// One output's settings and state, shared with its thread.
struct RouteControl {
    delay_ms: AtomicU16,
    volume: AtomicU8,
    stop: AtomicBool,
    /// Why it stopped by itself, once it has.
    failed: Mutex<Option<String>>,
}

struct RouteRun {
    id: String,
    control: Arc<RouteControl>,
    thread: Option<JoinHandle<()>>,
}

/// Also play on for one source: a loopback of the speakers or headphones,
/// copied to each output added, each with its own delay and volume. Dropping
/// it stops everything.
pub struct Mirror {
    source: String,
    channels: u16,
    rate: u32,
    stop: Arc<AtomicBool>,
    sinks: Arc<Mutex<Vec<Sink>>>,
    source_failed: Arc<Mutex<Option<String>>>,
    capture: Option<JoinHandle<()>>,
    routes: Vec<RouteRun>,
}

impl Mirror {
    /// Starts listening to `source` (an endpoint id). Nothing plays until an
    /// output is added.
    pub fn start(source: &str) -> Result<Mirror, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let sinks: Arc<Mutex<Vec<Sink>>> = Arc::default();
        let source_failed: Arc<Mutex<Option<String>>> = Arc::default();
        let (ready, opened) = mpsc::channel();
        let thread = {
            let (source, stop, sinks, failed) = (source.to_string(), stop.clone(), sinks.clone(), source_failed.clone());
            std::thread::Builder::new()
                .name("also-play-on capture".into())
                .spawn(move || capture(&source, &stop, &sinks, &failed, ready))
                .map_err(|e| e.to_string())?
        };
        match opened.recv_timeout(OPEN_TIMEOUT) {
            Ok(Ok((channels, rate))) => Ok(Mirror {
                source: source.to_string(),
                channels,
                rate,
                stop,
                sinks,
                source_failed,
                capture: Some(thread),
                routes: Vec::new(),
            }),
            Ok(Err(error)) => {
                let _ = thread.join();
                Err(error)
            }
            Err(_) => {
                stop.store(true, Ordering::Relaxed);
                Err("Windows didn't open it in time".into())
            }
        }
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    /// Why the source stopped by itself (unplugged, say), once it has.
    pub fn source_failure(&self) -> Option<String> {
        let finished = self.capture.as_ref().is_none_or(|thread| thread.is_finished());
        let failed = self.source_failed.lock().ok().and_then(|failed| failed.clone());
        failed.or_else(|| finished.then(|| "it stopped".to_string()))
    }

    /// The outputs it is playing on now.
    pub fn playing(&self) -> Vec<String> {
        self.routes
            .iter()
            .filter(|route| route.thread.as_ref().is_some_and(|thread| !thread.is_finished()))
            .map(|route| route.id.clone())
            .collect()
    }

    pub fn has_route(&self, id: &str) -> bool {
        self.routes.iter().any(|route| route.id.eq_ignore_ascii_case(id))
    }

    /// Starts playing the copy on `id`, or says why it can't.
    pub fn add_route(&mut self, id: &str, delay_ms: u16, volume: u8) -> Result<(), String> {
        if self.has_route(id) {
            self.update_route(id, delay_ms, volume);
            return Ok(());
        }
        let buffer = Arc::new(Mutex::new(MirrorBuffer::new(self.channels as usize, BufferOptions::standard(self.rate))));
        let control = Arc::new(RouteControl {
            delay_ms: AtomicU16::new(delay_ms.min(MAX_DELAY_MS)),
            volume: AtomicU8::new(volume.min(super::MAX_LEVEL)),
            stop: AtomicBool::new(false),
            failed: Mutex::new(None),
        });
        let (ready, opened) = mpsc::channel();
        let thread = {
            let (id, buffer, control, channels, rate) =
                (id.to_string(), buffer.clone(), control.clone(), self.channels, self.rate);
            std::thread::Builder::new()
                .name("also-play-on output".into())
                .spawn(move || render(&id, channels, rate, &buffer, &control, ready))
                .map_err(|e| e.to_string())?
        };
        match opened.recv_timeout(OPEN_TIMEOUT) {
            Ok(Ok(())) => {
                if let Ok(mut sinks) = self.sinks.lock() {
                    sinks.push(Sink { id: id.to_string(), buffer });
                }
                self.routes.push(RouteRun { id: id.to_string(), control, thread: Some(thread) });
                Ok(())
            }
            Ok(Err(error)) => {
                let _ = thread.join();
                Err(error)
            }
            Err(_) => {
                control.stop.store(true, Ordering::Relaxed);
                Err("Windows didn't open it in time".into())
            }
        }
    }

    /// A new delay or volume for `id`, taken up within a block.
    pub fn update_route(&self, id: &str, delay_ms: u16, volume: u8) {
        if let Some(route) = self.routes.iter().find(|route| route.id.eq_ignore_ascii_case(id)) {
            route.control.delay_ms.store(delay_ms.min(MAX_DELAY_MS), Ordering::Relaxed);
            route.control.volume.store(volume.min(super::MAX_LEVEL), Ordering::Relaxed);
        }
    }

    /// Stops playing on `id`.
    pub fn remove_route(&mut self, id: &str) {
        if let Ok(mut sinks) = self.sinks.lock() {
            sinks.retain(|sink| !sink.id.eq_ignore_ascii_case(id));
        }
        let (gone, kept) = std::mem::take(&mut self.routes).into_iter().partition(|r| r.id.eq_ignore_ascii_case(id));
        self.routes = kept;
        stop_routes(gone);
    }

    /// The outputs that stopped by themselves since last asked, with why;
    /// they are taken out.
    pub fn take_failed(&mut self) -> Vec<(String, String)> {
        let failed: Vec<(String, String)> = self
            .routes
            .iter()
            .filter(|route| route.thread.as_ref().is_none_or(|thread| thread.is_finished()))
            .map(|route| {
                let why = route.control.failed.lock().ok().and_then(|failed| failed.clone());
                (route.id.clone(), why.unwrap_or_else(|| "it stopped".into()))
            })
            .collect();
        for (id, _) in &failed {
            self.remove_route(id);
        }
        failed
    }
}

impl Drop for Mirror {
    fn drop(&mut self) {
        if let Ok(mut sinks) = self.sinks.lock() {
            sinks.clear();
        }
        stop_routes(std::mem::take(&mut self.routes));
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.capture.take() {
            let _ = thread.join();
        }
    }
}

fn stop_routes(routes: Vec<RouteRun>) {
    for route in &routes {
        route.control.stop.store(true, Ordering::Relaxed);
    }
    for mut route in routes {
        if let Some(thread) = route.thread.take() {
            let _ = thread.join();
        }
    }
}

type Opened<T> = mpsc::Sender<Result<T, String>>;

/// The loopback of `source`, written to every sink until told to stop or
/// until Windows takes the device away.
fn capture(
    source: &str,
    stop: &AtomicBool,
    sinks: &Mutex<Vec<Sink>>,
    failed: &Mutex<Option<String>>,
    ready: Opened<(u16, u32)>,
) {
    let _ = wasapi::initialize_mta();
    let opened = (|| {
        let device = find_device(source)?;
        let mut client = device.get_iaudioclient().map_err(|e| e.to_string())?;
        let mix = client.get_mixformat().map_err(|e| e.to_string())?;
        let (channels, rate) = (mix.get_nchannels(), mix.get_samplespersec());
        let mode = StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: CAPTURE_HNS };
        client
            .initialize_client(&float_format(channels, rate), Direction::Capture, mode, None)
            .map_err(|e| e.to_string())?;
        let event = client.set_get_eventhandle().map_err(|e| e.to_string())?;
        let reader = client.get_audiocaptureclient().map_err(|e| e.to_string())?;
        client.start_stream().map_err(|e| e.to_string())?;
        Ok::<_, String>((client, event, reader, channels, rate))
    })();
    let (client, event, reader, channels, rate) = match opened {
        Ok(stream) => stream,
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    let _ = ready.send(Ok((channels, rate)));
    let frame_bytes = channels as usize * 4;
    let mut bytes: VecDeque<u8> = VecDeque::new();
    let mut raw: Vec<u8> = Vec::new();
    let mut samples: Vec<f32> = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        // A timeout only means nothing is playing right now, but the stream
        // is asked anyway: a device that went away sends no more events,
        // and only the asking finds that out.
        let _ = event.wait_for_event(WAIT_MS);
        loop {
            match reader.get_next_packet_size() {
                Ok(Some(0)) | Ok(None) => break,
                Ok(Some(_)) => {
                    if let Err(error) = reader.read_from_device_to_deque(&mut bytes) {
                        set_failed(failed, error.to_string());
                        return;
                    }
                }
                Err(error) => {
                    set_failed(failed, error.to_string());
                    let _ = client.stop_stream();
                    return;
                }
            }
        }
        let whole = bytes.len() / frame_bytes * frame_bytes;
        raw.clear();
        raw.extend(bytes.drain(..whole));
        samples.clear();
        samples.extend(raw.as_chunks::<4>().0.iter().map(|four| f32::from_le_bytes(*four)));
        if samples.is_empty() {
            continue;
        }
        if let Ok(sinks) = sinks.lock() {
            for sink in sinks.iter() {
                if let Ok(mut buffer) = sink.buffer.lock() {
                    buffer.write(&samples);
                }
            }
        }
    }
    let _ = client.stop_stream();
}

/// Plays `buffer` on `id` through its delay and volume, until told to stop
/// or until Windows takes the device away.
fn render(id: &str, channels: u16, rate: u32, buffer: &Mutex<MirrorBuffer>, control: &RouteControl, ready: Opened<()>) {
    let _ = wasapi::initialize_mta();
    let opened = (|| {
        let device = find_device(id)?;
        let mut client: AudioClient = device.get_iaudioclient().map_err(|e| e.to_string())?;
        let mode = StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: RENDER_HNS };
        client
            .initialize_client(&float_format(channels, rate), Direction::Render, mode, None)
            .map_err(|e| e.to_string())?;
        let event = client.set_get_eventhandle().map_err(|e| e.to_string())?;
        let writer = client.get_audiorenderclient().map_err(|e| e.to_string())?;
        // Silence first, so it starts on a full buffer.
        let space = client.get_available_space_in_frames().map_err(|e| e.to_string())? as usize;
        writer.write_to_device(&vec![0_u8; space * channels as usize * 4], None).map_err(|e| e.to_string())?;
        client.start_stream().map_err(|e| e.to_string())?;
        Ok::<_, String>((client, event, writer))
    })();
    let (client, event, writer) = match opened {
        Ok(stream) => stream,
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    let _ = ready.send(Ok(()));
    let channels = channels as usize;
    let delay_ms = |control: &RouteControl| f64::from(control.delay_ms.load(Ordering::Relaxed));
    let mut delay = DelayLine::new(
        channels,
        frames_for(f64::from(MAX_DELAY_MS), rate),
        frames_for(DELAY_CROSSFADE_MS, rate),
        frames_for(delay_ms(control), rate),
    );
    let mut gain = GainStage::new(channels, GainStage::from_percent(control.volume.load(Ordering::Relaxed)));
    let mut samples: Vec<f32> = Vec::new();
    let mut bytes: Vec<u8> = Vec::new();
    while !control.stop.load(Ordering::Relaxed) {
        // As in the capture: asked after a timeout too, so a stream that
        // stopped answering is found out rather than shown as playing.
        let _ = event.wait_for_event(WAIT_MS);
        let space = match client.get_available_space_in_frames() {
            Ok(space) => space as usize,
            Err(error) => {
                set_failed(&control.failed, error.to_string());
                return;
            }
        };
        if space == 0 {
            continue;
        }
        samples.resize(space * channels, 0.0);
        if let Ok(mut buffer) = buffer.lock() {
            buffer.read(&mut samples);
        } else {
            samples.fill(0.0);
        }
        delay.set_delay(frames_for(delay_ms(control), rate));
        delay.process(&mut samples);
        gain.set_gain(GainStage::from_percent(control.volume.load(Ordering::Relaxed)));
        gain.process(&mut samples);
        bytes.clear();
        bytes.extend(samples.iter().flat_map(|sample| sample.clamp(-1.0, 1.0).to_le_bytes()));
        if let Err(error) = writer.write_to_device(&bytes, None) {
            set_failed(&control.failed, error.to_string());
            return;
        }
    }
    let _ = client.stop_stream();
}

fn set_failed(failed: &Mutex<Option<String>>, why: String) {
    if let Ok(mut failed) = failed.lock() {
        *failed = Some(why);
    }
}
