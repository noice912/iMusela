//! Media sessions from the Windows system media transport controls.
//! Driven entirely by the system's change events: no polling, no timers.

use std::{
    sync::{mpsc::Sender, Arc, Mutex},
    thread,
};

use windows::{
    Foundation::TypedEventHandler,
    Media::Control::{
        GlobalSystemMediaTransportControlsSession as OsSession,
        GlobalSystemMediaTransportControlsSessionManager as OsManager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
    },
    Storage::Streams::{DataReader, IRandomAccessStreamReference},
    Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED},
};

use super::{
    source_app_from_id, Command, CoverCache, MediaControl, MediaEvent, MediaSource, Session, Track,
};

/// 100-nanosecond ticks per millisecond.
const TICKS_PER_MS: i64 = 10_000;
/// Windows counts time from 1601; this is 1970 on that count, in milliseconds.
const UNIX_EPOCH_MS: i64 = 11_644_473_600_000;

pub struct WindowsMediaSource;

impl WindowsMediaSource {
    pub fn new() -> Self {
        WindowsMediaSource
    }
}

impl Default for WindowsMediaSource {
    fn default() -> Self {
        Self::new()
    }
}

impl MediaSource for WindowsMediaSource {
    fn sessions(&self) -> Vec<Session> {
        // Own thread so the blocking calls never run on a UI thread.
        thread::spawn(|| {
            init_apartment();
            let Ok(manager) = request_manager() else {
                return Vec::new();
            };
            snapshot(&manager, &mut CoverCache::new())
        })
        .join()
        .unwrap_or_default()
    }

    fn subscribe(&self, tx: Sender<MediaEvent>) {
        // One thread owns the subscription for the life of the process. It parks
        // after setting up, which keeps its apartment alive; it never wakes.
        thread::spawn(move || {
            init_apartment();
            let manager = match request_manager() {
                Ok(manager) => manager,
                Err(err) => {
                    eprintln!("media sessions unavailable: {err}");
                    let _ = tx.send(MediaEvent::Changed(Vec::new()));
                    return;
                }
            };
            let shared = Arc::new(Shared {
                manager,
                gate: Mutex::new(Gate {
                    tx,
                    subs: Vec::new(),
                    covers: CoverCache::new(),
                }),
            });
            let on_sessions = shared.clone();
            let handler = TypedEventHandler::new(move |_, _| {
                refresh(&on_sessions);
                Ok(())
            });
            if let Err(err) = shared.manager.SessionsChanged(&handler) {
                eprintln!("could not watch media sessions: {err}");
                if let Ok(gate) = shared.gate.lock() {
                    let _ = gate.tx.send(MediaEvent::Changed(Vec::new()));
                }
                return;
            }
            refresh(&shared);
            loop {
                thread::park();
            }
        });
    }
}

/// Presses a player's buttons through the system, the way the media keys do.
pub struct WindowsMediaControl;

impl MediaControl for WindowsMediaControl {
    fn send(&self, id: &str, command: Command) -> Result<(), String> {
        init_apartment();
        let said = |error: windows::core::Error| error.message().to_string();
        let sessions = request_manager().and_then(|manager| manager.GetSessions()).map_err(said)?;
        let session = sessions
            .into_iter()
            .find(|session| session_id(session) == id)
            .ok_or("that player is not running")?;
        let asked = match command {
            Command::Play => session.TryPlayAsync(),
            Command::Pause => session.TryPauseAsync(),
            Command::Toggle => session.TryTogglePlayPauseAsync(),
            Command::Next => session.TrySkipNextAsync(),
            Command::Previous => session.TrySkipPreviousAsync(),
            Command::Seek(ms) => {
                session.TryChangePlaybackPositionAsync((ms as i64).saturating_mul(TICKS_PER_MS))
            }
        };
        match asked.and_then(|answer| answer.join()).map_err(said)? {
            true => Ok(()),
            false => Err("the player did not take it".to_string()),
        }
    }
}

fn init_apartment() {
    // Multithreaded, so blocking on async results is safe. An error means this
    // thread is already initialised, which is fine.
    let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
}

fn request_manager() -> windows::core::Result<OsManager> {
    OsManager::RequestAsync()?.join()
}

struct Shared {
    manager: OsManager,
    gate: Mutex<Gate>,
}

/// Everything that changes after start-up. One lock keeps snapshots in order.
struct Gate {
    tx: Sender<MediaEvent>,
    subs: Vec<Subscription>,
    covers: CoverCache,
}

/// The change events we hold on one session, removed when the session goes away.
/// Sessions are told apart by the system object, since two can share a source app id.
struct Subscription {
    session: OsSession,
    tokens: [i64; 3],
}

impl Subscription {
    fn remove(&self) {
        let [props, playback, timeline] = self.tokens;
        let _ = self.session.RemoveMediaPropertiesChanged(props);
        let _ = self.session.RemovePlaybackInfoChanged(playback);
        let _ = self.session.RemoveTimelinePropertiesChanged(timeline);
    }
}

/// The set of sessions changed: follow the new set, then publish.
fn refresh(shared: &Arc<Shared>) {
    let Ok(mut gate) = shared.gate.lock() else {
        return;
    };
    let current: Vec<OsSession> = shared
        .manager
        .GetSessions()
        .map(|list| list.into_iter().collect())
        .unwrap_or_default();
    let ids: Vec<String> = current.iter().map(session_id).collect();

    gate.subs.retain(|sub| {
        let keep = current.contains(&sub.session);
        if !keep {
            sub.remove();
        }
        keep
    });
    for session in &current {
        if gate.subs.iter().any(|sub| &sub.session == session) {
            continue;
        }
        if let Some(tokens) = subscribe_session(shared, session) {
            gate.subs.push(Subscription {
                session: session.clone(),
                tokens,
            });
        }
    }
    gate.covers.keep_only(&ids);
    send_snapshot(shared, &mut gate);
}

/// Something about a session changed: publish.
fn publish(shared: &Arc<Shared>) {
    if let Ok(mut gate) = shared.gate.lock() {
        send_snapshot(shared, &mut gate);
    }
}

/// A session's song details changed: its cover may be new, so read it again.
fn publish_new_details(shared: &Arc<Shared>, id: &str) {
    if let Ok(mut gate) = shared.gate.lock() {
        gate.covers.forget(id);
        send_snapshot(shared, &mut gate);
    }
}

fn send_snapshot(shared: &Shared, gate: &mut Gate) {
    let sessions = snapshot(&shared.manager, &mut gate.covers);
    // The receiver going away means the app is shutting down.
    let _ = gate.tx.send(MediaEvent::Changed(sessions));
}

fn subscribe_session(shared: &Arc<Shared>, session: &OsSession) -> Option<[i64; 3]> {
    // One handler per event; these two only republish the snapshot.
    macro_rules! handler {
        () => {{
            let shared = shared.clone();
            TypedEventHandler::new(move |_, _| {
                publish(&shared);
                Ok(())
            })
        }};
    }
    let details_changed = {
        let shared = shared.clone();
        let id = session_id(session);
        TypedEventHandler::new(move |_, _| {
            publish_new_details(&shared, &id);
            Ok(())
        })
    };
    let props = session.MediaPropertiesChanged(&details_changed).ok()?;
    let playback = match session.PlaybackInfoChanged(&handler!()) {
        Ok(token) => token,
        Err(_) => {
            let _ = session.RemoveMediaPropertiesChanged(props);
            return None;
        }
    };
    let timeline = match session.TimelinePropertiesChanged(&handler!()) {
        Ok(token) => token,
        Err(_) => {
            let _ = session.RemoveMediaPropertiesChanged(props);
            let _ = session.RemovePlaybackInfoChanged(playback);
            return None;
        }
    };
    Some([props, playback, timeline])
}

fn session_id(session: &OsSession) -> String {
    session
        .SourceAppUserModelId()
        .map(|id| id.to_string())
        .unwrap_or_default()
}

/// A fresh reading of every session. Sessions the system fails to read are skipped.
fn snapshot(manager: &OsManager, covers: &mut CoverCache) -> Vec<Session> {
    let Ok(list) = manager.GetSessions() else {
        return Vec::new();
    };
    let mut out: Vec<Session> = Vec::new();
    for os in list {
        let id = session_id(&os);
        if out.iter().any(|s| s.id == id) {
            continue;
        }
        if let Some(session) = read_session(&os, id, covers) {
            out.push(session);
        }
    }
    out
}

fn read_session(os: &OsSession, id: String, covers: &mut CoverCache) -> Option<Session> {
    let playing = os
        .GetPlaybackInfo()
        .and_then(|info| info.PlaybackStatus())
        .map(|status| status == PlaybackStatus::Playing)
        .unwrap_or(false);

    let timeline = os.GetTimelineProperties().ok();
    let (position_ms, duration_ms, position_stamp_ms) = match &timeline {
        Some(t) => {
            let start = t.StartTime().map(|d| d.Duration).unwrap_or(0);
            let end = t.EndTime().map(|d| d.Duration).unwrap_or(0);
            let position = t.Position().map(|d| d.Duration).unwrap_or(0);
            let duration = (end - start) / TICKS_PER_MS;
            // A player that never reported leaves this at the year 1601.
            let stamp = t
                .LastUpdatedTime()
                .map(|at| at.UniversalTime / TICKS_PER_MS - UNIX_EPOCH_MS)
                .unwrap_or(0);
            (
                ((position - start) / TICKS_PER_MS).max(0) as u64,
                (duration > 0).then_some(duration as u64),
                (stamp > 0).then_some(stamp as u64),
            )
        }
        None => (0, None, None),
    };

    let track = os
        .TryGetMediaPropertiesAsync()
        .and_then(|op| op.join())
        .ok()
        .map(|props| {
            let title = props.Title().map(|s| s.to_string()).unwrap_or_default();
            let artist = props.Artist().map(|s| s.to_string()).unwrap_or_default();
            let album = props.AlbumTitle().map(|s| s.to_string()).unwrap_or_default();
            let (artist, album) = super::artist_and_album(&source_app_from_id(&id), &artist, &album);
            let key = format!("{title}\u{0}{artist}\u{0}{album}");
            let cover = covers.get_or_read(&id, &key, || {
                props.Thumbnail().ok().and_then(|t| read_stream(&t))
            });
            Track {
                title,
                artist,
                album,
                duration_ms,
                artwork: cover,
            }
        });

    Some(Session {
        app: source_app_from_id(&id),
        id,
        track,
        playing,
        position_ms,
        position_stamp_ms,
    })
}

fn read_stream(
    reference: &IRandomAccessStreamReference,
) -> Option<Vec<u8>> {
    let stream = reference.OpenReadAsync().ok()?.join().ok()?;
    let size = u32::try_from(stream.Size().ok()?).ok()?;
    if size == 0 {
        return None;
    }
    let reader = DataReader::CreateDataReader(&stream).ok()?;
    reader.LoadAsync(size).ok()?.join().ok()?;
    let mut bytes = vec![0u8; size as usize];
    reader.ReadBytes(&mut bytes).ok()?;
    Some(bytes)
}
