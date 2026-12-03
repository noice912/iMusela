//! The private line between the app and the host program a browser starts: a
//! named pipe that only this user can open, a signal that says the app is
//! listening, and the entry that tells Chrome and Edge where the host is.

use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use windows::core::{HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{
    CloseHandle, LocalFree, ERROR_IO_PENDING, ERROR_NO_DATA, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED,
    ERROR_SUCCESS, GENERIC_READ, GENERIC_WRITE, HANDLE, HLOCAL, WAIT_OBJECT_0,
};
use windows::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo,
    SDDL_REVISION_1, SE_KERNEL_OBJECT,
};
use windows::Win32::Security::{
    EqualSid, GetTokenInformation, TokenUser, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR,
    PSID, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, ReadFile, WriteFile, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED,
    FILE_SHARE_NONE, OPEN_EXISTING, PIPE_ACCESS_DUPLEX, SECURITY_IDENTIFICATION,
    SECURITY_SQOS_PRESENT,
};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, GetNamedPipeServerProcessId,
    WaitNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT,
};
use windows::Win32::System::Registry::{RegDeleteKeyW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};
use windows::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, OpenProcess, OpenProcessToken, QueryFullProcessImageNameW,
    ResetEvent, SetEvent, WaitForMultipleObjects, WaitForSingleObject, INFINITE,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};

use super::{host_manifest, HOST_NAME, MOST_FRAME_BYTES};

/// The channel the app and its host use. Tests use their own.
pub const MAIN: &str = "main";

/// How many browsers may be connected at once.
const MOST_BROWSERS: u32 = 4;

/// Where Chrome and Edge look for a host, under the user's own registry.
const BROWSERS: [&str; 2] = [
    r"Software\Google\Chrome\NativeMessagingHosts",
    r"Software\Microsoft\Edge\NativeMessagingHosts",
];

fn os(error: windows::core::Error) -> io::Error {
    io::Error::from_raw_os_error(error.code().0 & 0xFFFF)
}

/// The user this program runs as.
struct Me {
    /// A `TOKEN_USER`, kept so the SID inside it stays valid.
    token_user: Vec<u64>,
    sid: String,
}

impl Me {
    fn find() -> io::Result<Me> {
        unsafe {
            let mut token = HANDLE::default();
            OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).map_err(os)?;
            let mut needed = 0u32;
            let _ = GetTokenInformation(token, TokenUser, None, 0, &mut needed);
            let mut token_user = vec![0u64; needed as usize / 8 + 1];
            let read = GetTokenInformation(
                token,
                TokenUser,
                Some(token_user.as_mut_ptr().cast()),
                needed,
                &mut needed,
            );
            let _ = CloseHandle(token);
            read.map_err(os)?;
            let mut me = Me {
                token_user,
                sid: String::new(),
            };
            let mut text = PWSTR::null();
            ConvertSidToStringSidW(me.psid(), &mut text).map_err(os)?;
            let sid = text.to_string();
            LocalFree(Some(HLOCAL(text.0.cast())));
            me.sid = sid.map_err(io::Error::other)?;
            Ok(me)
        }
    }

    fn psid(&self) -> PSID {
        unsafe { (*self.token_user.as_ptr().cast::<TOKEN_USER>()).User.Sid }
    }

    fn pipe_name(&self, channel: &str) -> HSTRING {
        HSTRING::from(format!(r"\\.\pipe\{HOST_NAME}.{channel}.{}", self.sid))
    }

    fn signal_name(&self, channel: &str) -> HSTRING {
        HSTRING::from(format!(r"Local\{HOST_NAME}.{channel}.up.{}", self.sid))
    }

    /// Whether this user owns the thing behind `handle`.
    fn owns(&self, handle: HANDLE) -> bool {
        unsafe {
            let mut owner = PSID::default();
            let mut descriptor = PSECURITY_DESCRIPTOR::default();
            let read = GetSecurityInfo(
                handle,
                SE_KERNEL_OBJECT,
                OWNER_SECURITY_INFORMATION,
                Some(&mut owner),
                None,
                None,
                None,
                Some(&mut descriptor),
            );
            let mine = read == ERROR_SUCCESS
                && !owner.is_invalid()
                && EqualSid(owner, self.psid()).is_ok();
            if !descriptor.is_invalid() {
                LocalFree(Some(HLOCAL(descriptor.0)));
            }
            mine
        }
    }
}

/// Access for this user and nobody else.
struct OnlyMe(PSECURITY_DESCRIPTOR);

impl OnlyMe {
    fn new(me: &Me) -> io::Result<OnlyMe> {
        let rule = HSTRING::from(format!("O:{0}D:P(A;;GA;;;{0})", me.sid));
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                &rule,
                SDDL_REVISION_1,
                &mut descriptor,
                None,
            )
            .map_err(os)?;
        }
        Ok(OnlyMe(descriptor))
    }

    fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.0 .0,
            bInheritHandle: false.into(),
        }
    }
}

impl Drop for OnlyMe {
    fn drop(&mut self) {
        unsafe {
            LocalFree(Some(HLOCAL(self.0 .0)));
        }
    }
}

fn event(name: PCWSTR, guard: Option<&OnlyMe>) -> io::Result<HANDLE> {
    let attributes = guard.map(OnlyMe::attributes);
    unsafe {
        CreateEventW(
            attributes.as_ref().map(|a| a as *const _),
            true,
            false,
            name,
        )
        .map_err(os)
    }
}

/// Waits for something started on `handle` to finish, or for `stop`.
fn finish(
    handle: HANDLE,
    stop: HANDLE,
    overlapped: &OVERLAPPED,
    started: windows::core::Result<()>,
) -> io::Result<usize> {
    unsafe {
        if let Err(error) = started {
            if error.code() == ERROR_PIPE_CONNECTED.to_hresult() {
                return Ok(0);
            }
            if error.code() != ERROR_IO_PENDING.to_hresult() {
                return Err(os(error));
            }
            if WaitForMultipleObjects(&[overlapped.hEvent, stop], false, INFINITE) != WAIT_OBJECT_0
            {
                // Stopped: take the request back, and wait until it really is back.
                let _ = CancelIoEx(handle, Some(overlapped));
                let mut ignored = 0;
                let _ = GetOverlappedResult(handle, overlapped, &mut ignored, true);
                return Err(ErrorKind::ConnectionAborted.into());
            }
        }
        let mut count = 0;
        GetOverlappedResult(handle, overlapped, &mut count, false).map_err(os)?;
        Ok(count as usize)
    }
}

/// One end of the line. Reading and writing may happen at once, from two threads.
pub struct Pipe {
    handle: HANDLE,
    read_done: HANDLE,
    write_done: HANDLE,
    stop: HANDLE,
    writing: Mutex<()>,
}

// The handles are only used through calls that are safe from any thread.
unsafe impl Send for Pipe {}
unsafe impl Sync for Pipe {}

impl Pipe {
    fn new(handle: HANDLE) -> io::Result<Pipe> {
        let made = (|| {
            Ok::<_, io::Error>((
                event(PCWSTR::null(), None)?,
                event(PCWSTR::null(), None)?,
                event(PCWSTR::null(), None)?,
            ))
        })();
        match made {
            Ok((read_done, write_done, stop)) => Ok(Pipe {
                handle,
                read_done,
                write_done,
                stop,
                writing: Mutex::new(()),
            }),
            Err(error) => {
                unsafe {
                    let _ = CloseHandle(handle);
                }
                Err(error)
            }
        }
    }

    /// Ends whatever is waiting on this end, now and from here on.
    pub fn close(&self) {
        unsafe {
            let _ = SetEvent(self.stop);
        }
    }

    fn read_some(&self, buffer: &mut [u8]) -> io::Result<usize> {
        let mut overlapped = OVERLAPPED {
            hEvent: self.read_done,
            ..Default::default()
        };
        let started = unsafe { ReadFile(self.handle, Some(buffer), None, Some(&mut overlapped)) };
        match finish(self.handle, self.stop, &overlapped, started) {
            // The other end hung up: that is the end, not a fault.
            Err(error) if matches!(error.raw_os_error(), Some(109 | 232 | 233)) => Ok(0),
            other => other,
        }
    }

    fn write_some(&self, buffer: &[u8]) -> io::Result<usize> {
        let _one_at_a_time = self.writing.lock().map_err(|_| ErrorKind::Other)?;
        let mut overlapped = OVERLAPPED {
            hEvent: self.write_done,
            ..Default::default()
        };
        let started = unsafe { WriteFile(self.handle, Some(buffer), None, Some(&mut overlapped)) };
        finish(self.handle, self.stop, &overlapped, started)
    }
}

impl Read for &Pipe {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.read_some(buffer)
    }
}

impl Write for &Pipe {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.write_some(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.handle);
            let _ = CloseHandle(self.read_done);
            let _ = CloseHandle(self.write_done);
            let _ = CloseHandle(self.stop);
        }
    }
}

/// The app's side: where hosts come to connect.
pub struct Listener {
    name: HSTRING,
    guard: OnlyMe,
    /// The instance the next host will connect to.
    next: Mutex<Option<HANDLE>>,
    accepted: HANDLE,
    stop: HANDLE,
    up: HANDLE,
}

unsafe impl Send for Listener {}
unsafe impl Sync for Listener {}

impl Listener {
    /// Starts listening and says so. Fails when something else already has
    /// the name, so nobody can sit in the app's place.
    pub fn serve(channel: &str) -> io::Result<Listener> {
        let me = Me::find()?;
        let guard = OnlyMe::new(&me)?;
        let name = me.pipe_name(channel);
        let first = instance(&name, &guard, true)?;
        let made = (|| {
            let accepted = event(PCWSTR::null(), None)?;
            let stop = event(PCWSTR::null(), None)?;
            let up = event(PCWSTR(me.signal_name(channel).as_ptr()), Some(&guard))?;
            Ok::<_, io::Error>((accepted, stop, up))
        })();
        let (accepted, stop, up) = match made {
            Ok(events) => events,
            Err(error) => {
                unsafe {
                    let _ = CloseHandle(first);
                }
                return Err(error);
            }
        };
        unsafe {
            let _ = SetEvent(up);
        }
        Ok(Listener {
            name,
            guard,
            next: Mutex::new(Some(first)),
            accepted,
            stop,
            up,
        })
    }

    /// Waits for a host. Fails once `close` was called.
    pub fn accept(&self) -> io::Result<Pipe> {
        let waiting = self.next.lock().map_err(|_| ErrorKind::Other)?.take();
        let handle = match waiting {
            Some(handle) => handle,
            None => instance(&self.name, &self.guard, false)?,
        };
        loop {
            let mut overlapped = OVERLAPPED {
                hEvent: self.accepted,
                ..Default::default()
            };
            let started = unsafe { ConnectNamedPipe(handle, Some(&mut overlapped)) };
            match finish(handle, self.stop, &overlapped, started) {
                Ok(_) => break,
                // A host came and left before it was let in: wait for the next.
                Err(error) if error.raw_os_error() == Some(ERROR_NO_DATA.0 as i32) => unsafe {
                    let _ = DisconnectNamedPipe(handle);
                },
                Err(error) => {
                    unsafe {
                        let _ = CloseHandle(handle);
                    }
                    return Err(error);
                }
            }
        }
        // The next host finds a free place at once.
        if let Ok(following) = instance(&self.name, &self.guard, false) {
            if let Ok(mut next) = self.next.lock() {
                *next = Some(following);
            }
        }
        Pipe::new(handle)
    }

    /// Stops listening: `accept` fails from now on, and hosts are told the
    /// app is not there.
    pub fn close(&self) {
        unsafe {
            let _ = ResetEvent(self.up);
            let _ = SetEvent(self.stop);
        }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        unsafe {
            let _ = ResetEvent(self.up);
            if let Ok(mut next) = self.next.lock() {
                if let Some(handle) = next.take() {
                    let _ = CloseHandle(handle);
                }
            }
            let _ = CloseHandle(self.accepted);
            let _ = CloseHandle(self.stop);
            let _ = CloseHandle(self.up);
        }
    }
}

fn instance(name: &HSTRING, guard: &OnlyMe, first: bool) -> io::Result<HANDLE> {
    let mut open = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED;
    if first {
        open |= FILE_FLAG_FIRST_PIPE_INSTANCE;
    }
    let attributes = guard.attributes();
    let handle = unsafe {
        CreateNamedPipeW(
            name,
            open,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            MOST_BROWSERS,
            MOST_FRAME_BYTES as u32,
            MOST_FRAME_BYTES as u32,
            0,
            Some(&attributes),
        )
    };
    if handle.is_invalid() {
        return Err(io::Error::last_os_error());
    }
    Ok(handle)
}

/// The program at the app's end of `handle`.
fn server_program(handle: HANDLE) -> Option<PathBuf> {
    unsafe {
        let mut id = 0u32;
        GetNamedPipeServerProcessId(handle, &mut id).ok()?;
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let mut name = [0u16; 1024];
        let mut length = name.len() as u32;
        let read = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(name.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(process);
        read.ok()?;
        Some(PathBuf::from(String::from_utf16_lossy(
            &name[..length as usize],
        )))
    }
}

/// Whether two paths name the same file, however they are spelled.
fn same_file(one: &Path, other: &Path) -> bool {
    match (std::fs::canonicalize(one), std::fs::canonicalize(other)) {
        (Ok(one), Ok(other)) => {
            one.to_string_lossy().to_lowercase() == other.to_string_lossy().to_lowercase()
        }
        _ => false,
    }
}

/// The host's side: how it finds the app.
pub struct Door {
    me: Me,
    name: HSTRING,
    up: HANDLE,
    /// The only program the host will talk to.
    app: PathBuf,
}

unsafe impl Send for Door {}
unsafe impl Sync for Door {}

impl Door {
    /// `app` is the program that must be at the other end: this user owning
    /// the pipe is not enough, since anything running as them could have made it.
    pub fn new(channel: &str, app: &Path) -> io::Result<Door> {
        let me = Me::find()?;
        let guard = OnlyMe::new(&me)?;
        let up = event(PCWSTR(me.signal_name(channel).as_ptr()), Some(&guard))?;
        let name = me.pipe_name(channel);
        Ok(Door {
            me,
            name,
            up,
            app: app.to_path_buf(),
        })
    }

    /// Sleeps until the app says it is listening.
    pub fn wait(&self) {
        unsafe {
            WaitForSingleObject(self.up, INFINITE);
        }
    }

    /// The app said it was listening but was not: wait to be told again.
    pub fn forget(&self) {
        unsafe {
            let _ = ResetEvent(self.up);
        }
    }

    /// Connects to the app. Refuses a pipe that belongs to somebody else, or
    /// that some other program is serving.
    pub fn connect(&self) -> io::Result<Pipe> {
        let handle = match self.open() {
            Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY.0 as i32) => {
                unsafe {
                    let _ = WaitNamedPipeW(&self.name, 2000);
                }
                self.open()?
            }
            other => other?,
        };
        let trusted = self.me.owns(handle)
            && server_program(handle).is_some_and(|program| same_file(&program, &self.app));
        if !trusted {
            unsafe {
                let _ = CloseHandle(handle);
            }
            return Err(ErrorKind::PermissionDenied.into());
        }
        Pipe::new(handle)
    }

    fn open(&self) -> io::Result<HANDLE> {
        unsafe {
            CreateFileW(
                &self.name,
                GENERIC_READ.0 | GENERIC_WRITE.0,
                FILE_SHARE_NONE,
                None,
                OPEN_EXISTING,
                // The app may see who is calling, but never act as them.
                FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                None,
            )
            .map_err(os)
        }
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.up);
        }
    }
}

/// Tells Chrome and Edge where the host program is: writes its description to
/// `manifest` and points the two browsers at that file.
pub fn register(host: &Path, manifest: &Path) -> io::Result<()> {
    if let Some(folder) = manifest.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(manifest, host_manifest(&host.to_string_lossy()))?;
    let path: Vec<u16> = manifest
        .to_string_lossy()
        .encode_utf16()
        .chain([0])
        .collect();
    for browser in BROWSERS {
        let key = HSTRING::from(format!(r"{browser}\{HOST_NAME}"));
        let set = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &key,
                PCWSTR::null(),
                REG_SZ.0,
                Some(path.as_ptr().cast()),
                (path.len() * 2) as u32,
            )
        };
        if set != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(set.0 as i32));
        }
    }
    Ok(())
}

/// Takes that back.
pub fn unregister(manifest: &Path) {
    for browser in BROWSERS {
        let key = HSTRING::from(format!(r"{browser}\{HOST_NAME}"));
        unsafe {
            let _ = RegDeleteKeyW(HKEY_CURRENT_USER, &key);
        }
    }
    let _ = std::fs::remove_file(manifest);
}
