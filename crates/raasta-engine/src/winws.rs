//! `Engine` for winws2 on a kill-on-close Job Object, and foreign-process detection (A1, A9, A13).

use crate::download;
use raasta_core::{catalogue, Engine, EngineError, Strategy};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, TerminateProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const NAMES: [&str; 2] = ["winws.exe", "winws2.exe"];

pub struct Winws {
    /// Closed only when Raasta's process ends, however it ends: Windows then kills every engine in it (D6, A9).
    job: HANDLE,
    child: Option<Child>,
    engine_dir: PathBuf,
    /// The mode's one site-filter argument from `sites::write`, added to every profile (A14).
    pub filter: Option<String>,
}

// The job handle is only used through &mut self or read-only calls.
unsafe impl Send for Winws {}

impl Winws {
    pub fn new(engine_dir: PathBuf) -> Result<Winws, EngineError> {
        let os = |what: &str| EngineError::Os(format!("{what}: {}", std::io::Error::last_os_error()));
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return Err(os("CreateJobObject"));
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let ok = SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const _,
                std::mem::size_of_val(&info) as u32,
            );
            if ok == 0 {
                CloseHandle(job);
                return Err(os("SetInformationJobObject"));
            }
            Ok(Winws {
                job,
                child: None,
                engine_dir,
                filter: None,
            })
        }
    }
}

impl Winws {
    /// Puts `child` on the job, so it dies when Raasta does.
    fn adopt(&self, child: &Child) -> std::io::Result<()> {
        if unsafe { AssignProcessToJobObject(self.job, child.as_raw_handle() as HANDLE) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
}

impl Engine for Winws {
    fn start(&mut self, s: &Strategy) -> Result<(), EngineError> {
        self.stop();
        download::verify_installed(&self.engine_dir).map_err(|e| EngineError::Os(format!("engine files: {e:?}")))?;
        download::write_vendored(&self.engine_dir).map_err(|e| EngineError::Os(format!("blobs: {e}")))?;
        let args = match &self.filter {
            Some(f) => catalogue::with_site_filter(&s.args, f),
            None => s.args.clone(),
        };
        let bin = self.engine_dir.join("bin");
        let mut child = Command::new(bin.join("winws2.exe"))
            .args(&args)
            .current_dir(&bin)
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| EngineError::Os(format!("start winws2: {e}")))?;
        if let Err(e) = self.adopt(&child) {
            let _ = child.kill();
            return Err(EngineError::Os(format!("AssignProcessToJobObject: {e}")));
        }
        let deadline = Instant::now() + Duration::from_secs(1);
        while Instant::now() < deadline {
            if let Ok(Some(status)) = child.try_wait() {
                return Err(EngineError::ExitedEarly { code: status.code() });
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        self.child = Some(child);
        Ok(())
    }

    fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    fn foreign(&self) -> Vec<(String, u32)> {
        let ours = self.child.as_ref().map(|c| c.id());
        processes()
            .into_iter()
            .filter(|(name, pid)| NAMES.contains(&name.to_ascii_lowercase().as_str()) && Some(*pid) != ours)
            .collect()
    }

    fn end_foreign(&self) -> Result<(), EngineError> {
        for (name, pid) in self.foreign() {
            unsafe {
                let h = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, pid);
                let ok = !h.is_null() && TerminateProcess(h, 1) != 0;
                if !h.is_null() {
                    // TerminateProcess returns before the process is gone; Connect would see it again.
                    WaitForSingleObject(h, 3000);
                    CloseHandle(h);
                }
                if !ok {
                    return Err(EngineError::Os(format!("couldn't end {name} ({pid})")));
                }
            }
        }
        Ok(())
    }
}

impl Drop for Winws {
    fn drop(&mut self) {
        self.stop();
        unsafe { CloseHandle(self.job) };
    }
}

/// Every running process: (exe name, PID).
fn processes() -> Vec<(String, u32)> {
    let mut out = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return out;
        }
        let mut e = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snap, &mut e) != 0;
        while more {
            let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
            out.push((String::from_utf16_lossy(&e.szExeFile[..len]), e.th32ProcessID));
            more = Process32NextW(snap, &mut e) != 0;
        }
        CloseHandle(snap);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_list_sees_this_process_else_foreign_engines_go_unnoticed() {
        let me = std::process::id();
        assert!(processes().iter().any(|(_, pid)| *pid == me));
    }

    /// Quit, a crash or Task Manager all end Raasta's process, which closes the job handle: Windows must then kill the
    /// engine, or it keeps filtering traffic with nothing to stop it (A9, D6). Dropping `Winws` closes the handle the
    /// same way; the child is not handed to it, so only the job can end it.
    #[test]
    fn closing_the_job_kills_the_engine() {
        let engines = Winws::new(std::env::temp_dir()).unwrap();
        let mut child = Command::new("ping")
            .args(["-n", "60", "127.0.0.1"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        engines.adopt(&child).unwrap();
        assert!(child.try_wait().unwrap().is_none(), "still running while Raasta runs");
        drop(engines);
        let deadline = Instant::now() + Duration::from_secs(5);
        while child.try_wait().unwrap().is_none() {
            assert!(Instant::now() < deadline, "the engine outlived the job");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
