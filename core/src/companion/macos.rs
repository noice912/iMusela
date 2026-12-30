//! The private line between the app and the host program on a Mac: a socket in
//! a folder only this user can enter. Each end checks that the other belongs
//! to the same user, and the host also that the program at the app's end is
//! the app. The app holds a lock while it listens; the system lets go of it
//! even when the app crashes, so a host is never fooled by what was left over.

use std::fs::{DirBuilder, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use super::{host_manifest, HOST_NAME};

/// The app's own channel; tests use others.
pub const MAIN: &str = "main";

/// Where each browser looks for host programs, under Application Support. A
/// browser that was never used here has no folder, and gets none.
const BROWSERS: [&str; 5] =
    ["Google/Chrome", "Microsoft Edge", "BraveSoftware/Brave-Browser", "Vivaldi", "Chromium"];

fn yes(answer: libc::c_int) -> io::Result<libc::c_int> {
    if answer < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(answer)
    }
}

fn me() -> libc::uid_t {
    unsafe { libc::geteuid() }
}

/// This user's own temporary folder, the same for every program they run
/// whatever its surroundings say.
fn folder() -> io::Result<PathBuf> {
    let mut buffer = [0u8; 1024];
    let length = unsafe { libc::confstr(libc::_CS_DARWIN_USER_TEMP_DIR, buffer.as_mut_ptr().cast(), buffer.len()) };
    if length < 2 || length > buffer.len() {
        return Err(ErrorKind::NotFound.into());
    }
    let base = std::str::from_utf8(&buffer[..length - 1]).map_err(|_| ErrorKind::InvalidData)?;
    let folder = Path::new(base).join("imusela");
    match DirBuilder::new().mode(0o700).create(&folder) {
        Err(error) if error.kind() != ErrorKind::AlreadyExists => return Err(error),
        _ => {}
    }
    let found = std::fs::symlink_metadata(&folder)?;
    if !found.is_dir() || found.uid() != me() || found.mode() & 0o077 != 0 {
        return Err(ErrorKind::PermissionDenied.into());
    }
    Ok(folder)
}

fn socket_path(folder: &Path, channel: &str) -> PathBuf {
    folder.join(format!("{channel}.sock"))
}

fn lock_file(folder: &Path, channel: &str) -> io::Result<File> {
    OpenOptions::new().read(true).write(true).create(true).truncate(false).mode(0o600).open(folder.join(format!("{channel}.lock")))
}

/// Whether the other end of `stream` belongs to this user.
fn is_mine(stream: &UnixStream) -> bool {
    let (mut user, mut group) = (libc::uid_t::MAX, 0);
    unsafe { libc::getpeereid(stream.as_raw_fd(), &mut user, &mut group) == 0 && user == me() }
}

/// The program at the other end of `stream`.
fn program(stream: &UnixStream) -> Option<PathBuf> {
    let mut pid: libc::pid_t = 0;
    let mut size = std::mem::size_of::<libc::pid_t>() as libc::socklen_t;
    let asked = unsafe {
        libc::getsockopt(stream.as_raw_fd(), libc::SOL_LOCAL, libc::LOCAL_PEERPID, (&mut pid as *mut libc::pid_t).cast(), &mut size)
    };
    if asked != 0 || pid <= 0 {
        return None;
    }
    let mut path = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    let length = unsafe { libc::proc_pidpath(pid, path.as_mut_ptr().cast(), path.len() as u32) };
    path.truncate(usize::try_from(length).ok().filter(|length| *length > 0)?);
    Some(PathBuf::from(String::from_utf8(path).ok()?))
}

fn same_file(one: &Path, other: &Path) -> bool {
    matches!((std::fs::metadata(one), std::fs::metadata(other)), (Ok(one), Ok(other)) if one.dev() == other.dev() && one.ino() == other.ino())
}

/// One end of the line. Reading and writing may happen at once, from two threads.
pub struct Pipe {
    stream: UnixStream,
    closed: AtomicBool,
}

impl Pipe {
    fn new(stream: UnixStream) -> Pipe {
        Pipe { stream, closed: AtomicBool::new(false) }
    }

    /// Ends whatever is waiting on this end, now and from here on.
    pub fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        let _ = self.stream.shutdown(std::net::Shutdown::Both);
    }
}

impl Read for &Pipe {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let got = (&self.stream).read(buffer);
        if self.closed.load(Ordering::SeqCst) {
            return Err(ErrorKind::ConnectionAborted.into());
        }
        match got {
            // The other end hung up: that is the end, not a fault.
            Err(error) if error.kind() == ErrorKind::ConnectionReset => Ok(0),
            other => other,
        }
    }
}

impl Write for &Pipe {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        (&self.stream).write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The app's side: where hosts come to connect.
pub struct Listener {
    listener: UnixListener,
    path: PathBuf,
    closed: AtomicBool,
    /// Written to once, to wake `accept`.
    bell: (UnixStream, UnixStream),
    /// Held for as long as the app listens.
    lock: File,
}

impl Listener {
    /// Starts listening. Fails when something else already does, so nobody
    /// can sit in the app's place.
    pub fn serve(channel: &str) -> io::Result<Listener> {
        let folder = folder()?;
        let lock = lock_file(&folder, channel)?;
        yes(unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) })?;
        // Whatever is there is left from an app that is gone: the lock was free.
        let path = socket_path(&folder, channel);
        match std::fs::remove_file(&path) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let listener = UnixListener::bind(&path)?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
        listener.set_nonblocking(true)?;
        Ok(Listener { listener, path, closed: AtomicBool::new(false), bell: UnixStream::pair()?, lock })
    }

    /// Waits for a host. Fails once `close` was called.
    pub fn accept(&self) -> io::Result<Pipe> {
        loop {
            if self.closed.load(Ordering::SeqCst) {
                return Err(ErrorKind::ConnectionAborted.into());
            }
            match self.listener.accept() {
                Ok((stream, _)) => {
                    if is_mine(&stream) {
                        stream.set_nonblocking(false)?;
                        return Ok(Pipe::new(stream));
                    }
                }
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    wait_for(&[self.listener.as_raw_fd(), self.bell.1.as_raw_fd()])?;
                }
                // A host came and left before it was let in: wait for the next.
                Err(error) if matches!(error.kind(), ErrorKind::ConnectionAborted | ErrorKind::Interrupted) => {}
                Err(error) => return Err(error),
            }
        }
    }

    /// Stops listening: `accept` fails from now on, and hosts find nobody.
    pub fn close(&self) {
        if !self.closed.swap(true, Ordering::SeqCst) {
            let _ = std::fs::remove_file(&self.path);
            let _ = (&self.bell.0).write_all(b"!");
            unsafe { libc::flock(self.lock.as_raw_fd(), libc::LOCK_UN) };
        }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.close();
    }
}

/// Sleeps until one of these can be read.
fn wait_for(ends: &[RawFd]) -> io::Result<()> {
    let mut asked: Vec<libc::pollfd> = ends.iter().map(|&fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 }).collect();
    match yes(unsafe { libc::poll(asked.as_mut_ptr(), asked.len() as libc::nfds_t, -1) }) {
        Err(error) if error.kind() != ErrorKind::Interrupted => Err(error),
        _ => Ok(()),
    }
}

/// The host's side: how it finds the app.
pub struct Door {
    folder: PathBuf,
    channel: String,
    /// The only program the host will talk to.
    app: PathBuf,
    /// Tells when anything in the folder changes.
    _changes: File,
    queue: OwnedQueue,
    /// The app's socket that was there and did not answer.
    dead: Mutex<Option<u64>>,
}

struct OwnedQueue(RawFd);

impl Drop for OwnedQueue {
    fn drop(&mut self) {
        unsafe {
            libc::close(self.0);
        }
    }
}

impl Door {
    /// `app` is the program that must be at the other end: this user owning
    /// the socket is not enough, since anything running as them could have made it.
    pub fn new(channel: &str, app: &Path) -> io::Result<Door> {
        let folder = folder()?;
        let changes = File::open(&folder)?;
        let queue = OwnedQueue(yes(unsafe { libc::kqueue() })?);
        // Noted from here on, so a change between a look and the sleep after
        // it is not missed.
        let note = libc::kevent {
            ident: changes.as_raw_fd() as usize,
            filter: libc::EVFILT_VNODE,
            flags: libc::EV_ADD | libc::EV_CLEAR,
            fflags: libc::NOTE_WRITE,
            data: 0,
            udata: std::ptr::null_mut(),
        };
        yes(unsafe { libc::kevent(queue.0, &note, 1, std::ptr::null_mut(), 0, std::ptr::null()) })?;
        Ok(Door { folder, channel: channel.to_string(), app: app.to_path_buf(), _changes: changes, queue, dead: Mutex::new(None) })
    }

    /// The app's socket, when an app that is there now made it.
    fn up(&self) -> Option<u64> {
        let lock = lock_file(&self.folder, &self.channel).ok()?;
        let free = unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_SH | libc::LOCK_NB) } == 0;
        if free {
            return None;
        }
        std::fs::symlink_metadata(socket_path(&self.folder, &self.channel)).ok().map(|found| found.ino())
    }

    /// Sleeps until the app is listening.
    pub fn wait(&self) {
        loop {
            let dead = self.dead.lock().map(|dead| *dead).unwrap_or(None);
            if self.up().is_some_and(|socket| Some(socket) != dead) {
                return;
            }
            let mut event: libc::kevent = unsafe { std::mem::zeroed() };
            let seen = unsafe { libc::kevent(self.queue.0, std::ptr::null(), 0, &mut event, 1, std::ptr::null()) };
            if seen < 0 && io::Error::last_os_error().kind() != ErrorKind::Interrupted {
                // Never in a tight circle, whatever went wrong.
                std::thread::sleep(std::time::Duration::from_secs(5));
            }
        }
    }

    /// The app was there but did not answer: wait until it is there afresh.
    pub fn forget(&self) {
        if let Ok(mut dead) = self.dead.lock() {
            *dead = self.up();
        }
    }

    /// Connects to the app. Refuses a socket that belongs to somebody else,
    /// or that some other program is serving.
    pub fn connect(&self) -> io::Result<Pipe> {
        let stream = UnixStream::connect(socket_path(&self.folder, &self.channel))?;
        if !is_mine(&stream) || !program(&stream).is_some_and(|program| same_file(&program, &self.app)) {
            return Err(ErrorKind::PermissionDenied.into());
        }
        Ok(Pipe::new(stream))
    }
}

fn support() -> io::Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or(ErrorKind::NotFound)?;
    Ok(PathBuf::from(home).join("Library/Application Support"))
}

/// Tells the browsers where the host program is: writes its description to
/// `manifest`, and a copy to where each browser on this Mac looks.
pub fn register(host: &Path, manifest: &Path) -> io::Result<()> {
    register_in(&support()?, host, manifest)
}

pub fn register_in(support: &Path, host: &Path, manifest: &Path) -> io::Result<()> {
    let text = host_manifest(&host.to_string_lossy());
    if let Some(folder) = manifest.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(manifest, &text)?;
    for browser in BROWSERS.iter().map(|browser| support.join(browser)).filter(|folder| folder.is_dir()) {
        let hosts = browser.join("NativeMessagingHosts");
        std::fs::create_dir_all(&hosts)?;
        std::fs::write(hosts.join(format!("{HOST_NAME}.json")), &text)?;
    }
    Ok(())
}

/// Takes that back.
pub fn unregister(manifest: &Path) {
    if let Ok(support) = support() {
        unregister_in(&support, manifest);
    }
}

pub fn unregister_in(support: &Path, manifest: &Path) {
    for browser in BROWSERS {
        let _ = std::fs::remove_file(support.join(browser).join("NativeMessagingHosts").join(format!("{HOST_NAME}.json")));
    }
    let _ = std::fs::remove_file(manifest);
}
