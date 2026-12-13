//! One copy per user and session: a later launch asks the running copy to show its window, then exits.
//!
//! Mutex `Raasta.Instance.<user SID>` (the installer can check it: keep the names in step) and the duplex pipe
//! `\\.\pipe\Raasta.Commands.{user}.{session}`, current user only; the client checks that the pipe's server runs as
//! the same user. A launch sends one line, `show`.

use std::ptr::{null, null_mut};
use std::thread;
use std::time::{Duration, Instant};

use super::wide;
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, LocalFree, ERROR_ALREADY_EXISTS, ERROR_IO_PENDING, ERROR_PIPE_CONNECTED, GENERIC_READ,
    GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE, WAIT_ABANDONED, WAIT_OBJECT_0,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{GetTokenInformation, TokenUser, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, ReadFile, WriteFile, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, OPEN_EXISTING,
    PIPE_ACCESS_DUPLEX,
};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeServerProcessId, WaitNamedPipeW, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
};
use windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, GetCurrentProcess, GetCurrentProcessId, OpenProcess, OpenProcessToken,
    WaitForSingleObject, INFINITE, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::System::WindowsProgramming::GetUserNameW;
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;

const IO_WAIT: Duration = Duration::from_secs(2);

pub enum Start {
    /// This process is the primary; call `Listener::listen` to hear later launches.
    Primary(Listener),
    /// The running copy was asked to show its window: exit now.
    Forwarded,
}

/// Holds the single-instance mutex for the life of the process.
pub struct Listener;

struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: we own this handle.
        unsafe { CloseHandle(self.0) };
    }
}
// SAFETY: a kernel handle may be used and closed from any thread.
unsafe impl Send for Handle {}

/// Becomes the primary or asks it to show its window. While another copy holds the mutex this alternates a send
/// (250 ms) with waiting for the mutex (250 ms) for up to 5 s: a copy still starting its listener gets the request,
/// and one that is shutting down is taken over instead of this launch quitting silently.
pub fn start() -> Start {
    let name = wide(&format!("Raasta.Instance.{}", user_of(None).unwrap_or_default()));
    // SAFETY: NUL-terminated name, default security. The handle stays open for the process: closing the last one
    // would free the name for a third copy.
    let (mutex, existed) = unsafe {
        let h = CreateMutexW(null(), 1, name.as_ptr());
        (h, GetLastError() == ERROR_ALREADY_EXISTS)
    };
    // A null handle (should not happen) is treated as "first": better two copies than none.
    if mutex.is_null() || !existed {
        return Start::Primary(Listener);
    }
    let slice = Duration::from_millis(250);
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if send(slice) {
            // SAFETY: our handle, not used after this.
            unsafe { CloseHandle(mutex) };
            return Start::Forwarded;
        }
        // SAFETY: a valid mutex handle that we keep open; released or abandoned (crashed owner) makes us primary.
        if matches!(
            unsafe { WaitForSingleObject(mutex, slice.as_millis() as u32) },
            WAIT_OBJECT_0 | WAIT_ABANDONED
        ) {
            return Start::Primary(Listener);
        }
    }
    Start::Primary(Listener)
}

impl Listener {
    /// Serves later launches on a new thread for the rest of the process; `on_show` runs on that thread.
    pub fn listen(self, on_show: impl Fn() + Send + 'static) {
        let _ = thread::Builder::new()
            .name("raasta-instance".into())
            .spawn(move || serve(&on_show));
    }
}

fn pipe_name() -> Vec<u16> {
    let mut buf = [0u16; 257];
    let mut len = buf.len() as u32;
    // SAFETY: the buffer and its length in characters are passed together.
    let user = if unsafe { GetUserNameW(buf.as_mut_ptr(), &mut len) } != 0 {
        String::from_utf16_lossy(&buf[..len.saturating_sub(1) as usize])
    } else {
        std::env::var("USERNAME").unwrap_or_default()
    };
    let mut session = 0u32;
    // SAFETY: plain out-parameter.
    unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) };
    wide(&format!(r"\\.\pipe\Raasta.Commands.{user}.{session}"))
}

/// The string SID of the user a process runs as: `pid`, or this process when None.
fn user_of(pid: Option<u32>) -> Option<String> {
    // SAFETY: handles are closed by `Handle` (the current-process pseudo-handle needs no close); the token buffer is
    // sized by the API; the SID string is LocalAlloc'd by the API and freed here.
    unsafe {
        let opened = match pid {
            Some(pid) => {
                let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                if h.is_null() {
                    return None;
                }
                Some(Handle(h))
            }
            None => None,
        };
        let process = opened.as_ref().map_or_else(|| GetCurrentProcess(), |h| h.0);
        let mut token = null_mut();
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let token = Handle(token);
        let mut buf = [0u64; 64];
        let mut len = 0u32;
        let size = size_of_val(&buf) as u32;
        if GetTokenInformation(token.0, TokenUser, buf.as_mut_ptr().cast(), size, &mut len) == 0 {
            return None;
        }
        let sid = (*buf.as_ptr().cast::<TOKEN_USER>()).User.Sid;
        let mut sid_str = null_mut();
        if ConvertSidToStringSidW(sid, &mut sid_str) == 0 {
            return None;
        }
        let sid_len = (0..).take_while(|&i| *sid_str.add(i) != 0).count();
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(sid_str, sid_len));
        LocalFree(sid_str.cast());
        Some(text)
    }
}

/// Runs one overlapped `call` on `pipe` and waits up to `ms` for it: the bytes moved, or None on an error or timeout
/// (the call is then cancelled).
unsafe fn overlapped(pipe: HANDLE, ms: u32, call: impl FnOnce(*mut OVERLAPPED) -> BOOL) -> Option<u32> {
    let event = CreateEventW(null(), 1, 0, null());
    if event.is_null() {
        return None;
    }
    let event = Handle(event);
    let mut ov = OVERLAPPED {
        hEvent: event.0,
        ..Default::default()
    };
    let ptr: *mut OVERLAPPED = &mut ov;
    if call(ptr) == 0 {
        match GetLastError() {
            // A client connected between CreateNamedPipeW and ConnectNamedPipe.
            ERROR_PIPE_CONNECTED => return Some(0),
            ERROR_IO_PENDING => {
                if WaitForSingleObject(event.0, ms) != WAIT_OBJECT_0 {
                    CancelIoEx(pipe, &ov);
                }
            }
            _ => return None,
        }
    }
    let mut moved = 0u32;
    // Waits for the cancelled call too, so `ov` outlives it.
    (GetOverlappedResult(pipe, &ov, &mut moved, 1) != 0).then_some(moved)
}

fn send(timeout: Duration) -> bool {
    let name = pipe_name();
    // SAFETY: NUL-terminated name; the handle is closed by `Handle`.
    let pipe = unsafe {
        if WaitNamedPipeW(name.as_ptr(), timeout.as_millis() as u32) == 0 {
            return false;
        }
        let access = GENERIC_READ | GENERIC_WRITE;
        let h = CreateFileW(
            name.as_ptr(),
            access,
            0,
            null(),
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED,
            null_mut(),
        );
        if h == INVALID_HANDLE_VALUE {
            return false;
        }
        Handle(h)
    };
    // Only a server running as this user is asked (another account could have squatted the name).
    let mut pid = 0u32;
    // SAFETY: plain out-parameter on our pipe handle.
    if unsafe { GetNamedPipeServerProcessId(pipe.0, &mut pid) } == 0 {
        return false;
    }
    if !user_of(None).is_some_and(|me| user_of(Some(pid)) == Some(me)) {
        return false;
    }
    // This launch came from the user, so it may take the foreground; pass that on, or Windows opens the running
    // copy's window behind the active one.
    // SAFETY: no pointers.
    unsafe { AllowSetForegroundWindow(pid) };
    let line = b"show\n";
    let ms = IO_WAIT.as_millis() as u32;
    // SAFETY: `line` outlives the call, which `overlapped` waits for.
    let written = unsafe {
        overlapped(pipe.0, ms, |ov| {
            WriteFile(pipe.0, line.as_ptr(), line.len() as u32, null_mut(), ov)
        })
    };
    written == Some(line.len() as u32)
}

/// `D:P(A;;GA;;;<current user SID>)`: only this user may open the pipe.
fn current_user_only() -> Option<SECURITY_ATTRIBUTES> {
    let sddl = wide(&format!("D:P(A;;GA;;;{})", user_of(None)?));
    // SAFETY: the descriptor is LocalAlloc'd by the API and lives for the process (reused by every instance).
    unsafe {
        let mut sd = null_mut();
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), SDDL_REVISION_1, &mut sd, null_mut())
            == 0
        {
            return None;
        }
        Some(SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd,
            bInheritHandle: 0,
        })
    }
}

/// A new pipe instance. `first`: fail if the name already exists, so nobody else's pipe is joined.
fn create(name: &[u16], sa: Option<&SECURITY_ATTRIBUTES>, first: bool) -> Option<Handle> {
    let mut mode = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED;
    if first {
        mode |= FILE_FLAG_FIRST_PIPE_INSTANCE;
    }
    // SAFETY: NUL-terminated name; `sa` (if any) outlives the call.
    let h = unsafe {
        CreateNamedPipeW(
            name.as_ptr(),
            mode,
            PIPE_TYPE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            PIPE_UNLIMITED_INSTANCES,
            512,
            512,
            0,
            sa.map_or(null(), |s| s as *const _),
        )
    };
    (h != INVALID_HANDLE_VALUE).then_some(Handle(h))
}

fn serve(on_show: &dyn Fn()) {
    let name = pipe_name();
    let sa = current_user_only();
    let mut next = None;
    loop {
        // With no instance of ours open, the name must be new.
        let Some(pipe) = next.take().or_else(|| create(&name, sa.as_ref(), true)) else {
            thread::sleep(Duration::from_millis(500));
            continue;
        };
        // SAFETY: our pipe handle; `overlapped` waits for the call.
        if unsafe { overlapped(pipe.0, INFINITE, |ov| ConnectNamedPipe(pipe.0, ov)) }.is_none() {
            continue;
        }
        // Open the next instance while this one is still ours, so the name is never free.
        next = create(&name, sa.as_ref(), false);
        let mut buf = [0u8; 16];
        let ms = IO_WAIT.as_millis() as u32;
        // SAFETY: `buf` outlives the call, which `overlapped` waits for.
        let got = unsafe {
            overlapped(pipe.0, ms, |ov| {
                ReadFile(pipe.0, buf.as_mut_ptr(), buf.len() as u32, null_mut(), ov)
            })
        };
        if got.is_some_and(|n| buf[..n as usize].starts_with(b"show")) {
            on_show();
        }
    }
}
