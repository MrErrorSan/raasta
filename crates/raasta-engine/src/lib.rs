//! Everything that touches Windows for the engine: setup download, `winws2` on a Job Object, site files, autostart.

pub mod autostart;
pub mod download;
pub mod sites;
pub mod winws;

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Creates `dir` and makes it admin-only for writing, recursively: owner Administrators, full control for
/// Administrators and SYSTEM, read for Users, nothing inherited from `%ProgramData%` (whose default lets any user
/// create files). An elevated app must not load arguments, lists or the task XML from where a normal program can write.
/// It works without elevation too when this user owns the folder, and then locks the user out of writing to it.
pub fn secure_data_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let icacls = |args: &[&str]| {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        let ok = Command::new(PathBuf::from(root).join("System32").join("icacls.exe"))
            .arg(dir)
            .args(args)
            .creation_flags(0x0800_0000)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?
            .success();
        if ok {
            Ok(())
        } else {
            Err(std::io::Error::other(format!("icacls {args:?} failed")))
        }
    };
    icacls(&["/setowner", "*S-1-5-32-544", "/T", "/C", "/Q"])?;
    // Drop any explicit entry added before Raasta ran (e.g. Everyone:F); `/grant:r` alone would keep it.
    icacls(&["/reset", "/T", "/C", "/Q"])?;
    icacls(&[
        "/inheritance:r",
        "/grant:r",
        "*S-1-5-32-544:(OI)(CI)F",
        "*S-1-5-18:(OI)(CI)F",
        "*S-1-5-32-545:(OI)(CI)RX",
        "/T",
        "/C",
        "/Q",
    ])
}
