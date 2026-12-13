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
    icacls(dir, &["/setowner", "*S-1-5-32-544", "/T", "/C", "/Q"])?;
    restrict(dir)
}

/// The folder alone gets the grants, as inheritable entries; everything inside is reset to inherit them. Granting
/// with `/T` instead left every file with an empty access list, unreadable even by Raasta (fixed 2026-12-14).
fn restrict(dir: &Path) -> std::io::Result<()> {
    icacls(
        dir,
        &[
            "/inheritance:r",
            "/grant:r",
            "*S-1-5-32-544:(OI)(CI)F",
            "*S-1-5-18:(OI)(CI)F",
            "*S-1-5-32-545:(OI)(CI)RX",
            "/C",
            "/Q",
        ],
    )?;
    // Also drops any explicit entry added before Raasta ran (e.g. Everyone:F). `dir\*` fails on an empty folder.
    if std::fs::read_dir(dir)?.next().is_some() {
        icacls(&dir.join("*"), &["/reset", "/T", "/C", "/Q"])?;
    }
    Ok(())
}

/// Unloads the WinDivert driver if it was loaded from `engine_dir` (A9). It stays loaded after the last engine exits
/// and locks `WinDivert64.sys`, so Quit and a repair call this. Another app's WinDivert is left alone.
pub fn unload_driver(engine_dir: &Path) {
    let qc = |args: &[&str]| {
        system32("sc.exe")
            .args(args)
            .stderr(Stdio::null())
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    };
    if !driver_is_ours(&qc(&["qc", "WinDivert"]), engine_dir) {
        return;
    }
    let _ = qc(&["stop", "WinDivert"]);
    for _ in 0..30 {
        let q = qc(&["query", "WinDivert"]);
        if !q.contains("RUNNING") && !q.contains("PENDING") {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

fn driver_is_ours(qc: &str, engine_dir: &Path) -> bool {
    let dir = engine_dir.to_string_lossy().to_lowercase();
    qc.lines()
        .any(|l| l.trim_start().starts_with("BINARY_PATH_NAME") && l.to_lowercase().contains(&dir))
}

fn system32(exe: &str) -> Command {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let mut c = Command::new(PathBuf::from(root).join("System32").join(exe));
    c.creation_flags(0x0800_0000).stdin(Stdio::null());
    c
}

fn icacls(path: &Path, args: &[&str]) -> std::io::Result<()> {
    let ok = system32("icacls.exe")
        .arg(path)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?
        .success();
    if ok {
        Ok(())
    } else {
        Err(std::io::Error::other(format!("icacls {args:?} failed")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Raasta secures its folder at every start and must still read its own files afterwards (state, config, engine).
    /// The first version left every file unreadable, so the second start fell back to first-run setup.
    #[test]
    fn data_dir_stays_readable_across_starts() {
        let dir = std::env::temp_dir().join(format!("raasta-acl-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("engine").join("bin")).unwrap();
        std::fs::write(dir.join("state.toml"), "last_rank = \"x\"").unwrap();
        std::fs::write(dir.join("engine").join("bin").join("winws2.exe"), "engine").unwrap();
        for start in 1..=2 {
            // Elevated (CI): the whole routine. Not elevated, `/setowner` is refused, so only the part that broke.
            if secure_data_dir(&dir).is_err() {
                restrict(&dir).unwrap();
            }
            assert_eq!(
                std::fs::read_to_string(dir.join("state.toml")).unwrap(),
                "last_rank = \"x\"",
                "start {start}"
            );
            assert_eq!(
                std::fs::read_to_string(dir.join("engine").join("bin").join("winws2.exe")).unwrap(),
                "engine",
                "start {start}"
            );
        }
        // Back to inherited entries, so the folder can be removed.
        let _ = icacls(&dir, &["/reset", "/T", "/C", "/Q"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Quit unloads only Raasta's own copy of the driver: stopping another app's WinDivert would cut that app off.
    #[test]
    fn only_our_own_driver_is_unloaded() {
        let ours = "SERVICE_NAME: WinDivert\r\n        BINARY_PATH_NAME   : \\??\\C:\\ProgramData\\Raasta\\engine\\bin\\WinDivert64.sys\r\n";
        let theirs = "        BINARY_PATH_NAME   : \\??\\C:\\Users\\me\\AppData\\Local\\Programs\\zapret2-gui\\bin\\WinDivert64.sys";
        let dir = Path::new(r"C:\ProgramData\Raasta\engine");
        assert!(driver_is_ours(ours, dir));
        assert!(!driver_is_ours(theirs, dir));
        assert!(!driver_is_ours("[SC] OpenService FAILED 1060", dir));
    }
}
