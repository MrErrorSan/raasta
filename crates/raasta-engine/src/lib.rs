//! Everything that touches Windows for the engine: setup download, `winws2` on a Job Object, site files, autostart.

pub mod autostart;
pub mod download;
pub mod sites;
pub mod winws;

use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
    GetNamedSecurityInfoW, SetNamedSecurityInfoW, SDDL_REVISION_1, SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    GetSecurityDescriptorDacl, DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION,
    PROTECTED_DACL_SECURITY_INFORMATION,
};

const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

/// The data folder's whole access list, sorted: read for Users, full control for Administrators and SYSTEM.
const ENTRIES: [&str; 3] = ["A;OICI;0x1200a9;;;BU", "A;OICI;FA;;;BA", "A;OICI;FA;;;SY"];

/// Creates `dir` and makes it admin-only for writing, recursively: owner Administrators, full control for
/// Administrators and SYSTEM, read for Users, nothing inherited from `%ProgramData%` (whose default lets any user
/// create files). An elevated app must not load arguments, lists or the task XML from where a normal program can write.
/// It works without elevation too when this user owns the folder, and then locks the user out of writing to it.
///
/// If other programs could write there until now, the updater's files in it are deleted unread. An error means that
/// nothing in the folder may be installed.
pub fn secure_data_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    // icacls would follow it, change the access of some other folder and report success.
    if is_link(dir) {
        return Err(std::io::Error::other("it is a link to another folder"));
    }
    let was_closed = is_closed(dir);
    icacls(dir, &["/setowner", "*S-1-5-32-544", "/Q"])?;
    grant(dir)?;
    if is_link(dir) || !is_closed(dir) {
        return Err(std::io::Error::other("other programs can still write to it"));
    }
    let deleted = if was_closed { Ok(()) } else { delete_updates(dir) };
    let inside = icacls(dir, &["/setowner", "*S-1-5-32-544", "/T", "/C", "/Q"]).and_then(|()| reset_contents(dir));
    // Nothing foreign can be in a folder that was closed all along, and a setup that is just finishing deletes its
    // files while icacls lists them.
    if was_closed {
        return Ok(());
    }
    deleted.and(inside)
}

fn is_link(dir: &Path) -> bool {
    std::fs::symlink_metadata(dir).map_or(true, |m| m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0)
}

/// Whether the folder has exactly the access that `secure_data_dir` gives it.
fn is_closed(dir: &Path) -> bool {
    access(dir).is_some_and(|sddl| sddl.starts_with("O:BA") && only_admins_write(&sddl))
}

/// Of a security descriptor as text: nothing inherited, and exactly `ENTRIES`.
fn only_admins_write(sddl: &str) -> bool {
    let Some((flags, entries)) = sddl.split_once("D:").and_then(|(_, list)| list.split_once('(')) else {
        return false;
    };
    let mut entries: Vec<&str> = entries.trim_end_matches(')').split(")(").collect();
    entries.sort_unstable();
    flags.contains('P') && entries == ENTRIES
}

/// The folder's owner and access list as SDDL text.
fn access(dir: &Path) -> Option<String> {
    let path: Vec<u16> = dir.as_os_str().encode_wide().chain(Some(0)).collect();
    let what = OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION;
    let (mut sd, mut text) = (null_mut(), null_mut());
    // SAFETY: a NUL-terminated path and out-parameters; both results are LocalAlloc'd by the API and freed here.
    unsafe {
        let (path, no) = (path.as_ptr(), null_mut());
        if GetNamedSecurityInfoW(path, SE_FILE_OBJECT, what, no, no, null_mut(), null_mut(), &mut sd) != 0 {
            return None;
        }
        let ok = ConvertSecurityDescriptorToStringSecurityDescriptorW(sd, SDDL_REVISION_1, what, &mut text, null_mut());
        LocalFree(sd);
        if ok == 0 {
            return None;
        }
        let len = (0..).take_while(|&i| *text.add(i) != 0).count();
        let sddl = String::from_utf16_lossy(std::slice::from_raw_parts(text, len));
        LocalFree(text.cast());
        Some(sddl)
    }
}

/// The updater's downloads and saved state. A link is removed, not followed.
fn delete_updates(dir: &Path) -> std::io::Result<()> {
    for name in ["update", "updates.json", "updates.json.tmp"] {
        let path = dir.join(name);
        let _ = std::fs::remove_file(&path).or_else(|_| std::fs::remove_dir_all(&path));
        if std::fs::symlink_metadata(&path).is_ok() {
            return Err(std::io::Error::other(format!("{name} can't be deleted")));
        }
    }
    Ok(())
}

/// The folder alone gets the grants, as inheritable entries; `reset_contents` makes everything inside inherit them.
/// Granting with `/T` instead left every file with an empty access list, unreadable even by Raasta (fixed 2026-12-14).
///
/// It replaces the whole list in one step. `icacls /inheritance:r /grant:r` kept what somebody had granted to another
/// account on the folder itself, so whoever made the folder first could go on writing to it (fixed 2026-12-31).
fn grant(dir: &Path) -> std::io::Result<()> {
    let wide = |s: &std::ffi::OsStr| -> Vec<u16> { s.encode_wide().chain(Some(0)).collect() };
    let path = wide(dir.as_os_str());
    let sddl = wide(format!("D:P({})", ENTRIES.join(")(")).as_ref());
    let (mut sd, mut dacl, mut present, mut defaulted) = (null_mut(), null_mut(), 0, 0);
    // SAFETY: NUL-terminated strings and out-parameters; `dacl` points into `sd`, which is freed after its last use.
    unsafe {
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), SDDL_REVISION_1, &mut sd, null_mut())
            == 0
        {
            return Err(std::io::Error::last_os_error());
        }
        let read = GetSecurityDescriptorDacl(sd, &mut present, &mut dacl, &mut defaulted) != 0;
        // Without a list, Windows would give everyone full control.
        let result = if read && present != 0 && !dacl.is_null() {
            let what = DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION;
            let no = null_mut();
            match SetNamedSecurityInfoW(path.as_ptr(), SE_FILE_OBJECT, what, no, no, dacl, null_mut()) {
                0 => Ok(()),
                code => Err(std::io::Error::from_raw_os_error(code as i32)),
            }
        } else {
            Err(std::io::Error::other("no access list to set"))
        };
        LocalFree(sd);
        result
    }
}

fn reset_contents(dir: &Path) -> std::io::Result<()> {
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
    /// Whoever made the folder first may have given others access to it: that has to go too, or they keep it.
    #[test]
    fn data_dir_stays_readable_across_starts() {
        let dir = std::env::temp_dir().join(format!("raasta-acl-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("engine").join("bin")).unwrap();
        std::fs::write(dir.join("state.toml"), "last_rank = \"x\"").unwrap();
        std::fs::write(dir.join("engine").join("bin").join("winws2.exe"), "engine").unwrap();
        icacls(&dir, &["/grant", "*S-1-1-0:(OI)(CI)F", "/Q"]).unwrap();
        for start in 1..=2 {
            // Elevated (CI): the whole routine. Not elevated, `/setowner` is refused, so only the part that broke.
            if secure_data_dir(&dir).is_err() {
                grant(&dir).unwrap();
                reset_contents(&dir).unwrap();
            }
            let now = access(&dir).unwrap();
            assert!(only_admins_write(&now), "start {start}: {now}");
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

    /// If this breaks, Raasta installs an update that another program put in the folder before Raasta closed it, or
    /// changes the access of whatever folder a planted link leads to.
    #[test]
    fn a_folder_others_could_write_to_is_not_trusted() {
        let root = std::env::temp_dir().join(format!("raasta-open-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (open, link) = (root.join("open"), root.join("link"));
        std::fs::create_dir_all(open.join("update")).unwrap();
        std::fs::write(open.join("update").join("setup.exe"), "x").unwrap();
        std::fs::write(open.join("updates.json"), "{}").unwrap();
        std::fs::write(open.join("config.toml"), "").unwrap();
        assert!(!is_closed(&open));
        let made = system32("cmd.exe")
            .args(["/c", "mklink", "/J"])
            .arg(&link)
            .arg(&open)
            .output()
            .unwrap();
        assert!(made.status.success());
        let before = access(&open);
        assert!(secure_data_dir(&link).is_err() && access(&open) == before);
        delete_updates(&open).unwrap();
        let left: Vec<_> = std::fs::read_dir(&open)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(left, ["config.toml"]);
        std::fs::remove_dir_all(&root).unwrap();
        // One more right for normal users is already too much, and so is anything inherited.
        let ours = "O:BAD:PAI(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)";
        assert!(only_admins_write(ours));
        assert!(!only_admins_write(&ours.replace("0x1200a9", "0x1201bf")));
        assert!(!only_admins_write(&ours.replace("PAI", "AI")));
        assert!(!only_admins_write(&format!("{ours}(A;;FA;;;WD)")));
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
