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

fn icacls(path: &Path, args: &[&str]) -> std::io::Result<()> {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let ok = Command::new(PathBuf::from(root).join("System32").join("icacls.exe"))
        .arg(path)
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
}
