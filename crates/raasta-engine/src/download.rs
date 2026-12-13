//! curl download, tar unpack, SHA-256 check against `pinned.toml` (A2). Task `engine-files`.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{fs, io};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Downloading { done: u64, total: u64 },
    Checking,
}

/// A2's three setup failures, each with its own message and Retry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetupError {
    /// "Couldn't download"
    Download,
    /// "Your antivirus removed a file"; `file` is relative to the engine dir, e.g. `bin/winws2.exe`.
    Antivirus { file: String },
    /// "The download was damaged": a hash mismatch, nothing is changed.
    Damaged,
}

#[derive(Deserialize)]
struct Pinned {
    url: String,
    size: u64,
    sha256: String,
    file: Vec<PinnedFile>,
}

#[derive(Deserialize)]
struct PinnedFile {
    src: String,
    dest: String,
    sha256: String,
}

fn pinned() -> Pinned {
    toml::from_str(include_str!("../../../data/pinned.toml")).expect("data/pinned.toml")
}

fn system32(exe: &str) -> Command {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let mut c = Command::new(PathBuf::from(root).join("System32").join(exe));
    c.creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c
}

/// Downloads the pinned archive and installs its files into `engine_dir`, or changes nothing there.
pub fn install(engine_dir: &Path, on_step: &mut dyn FnMut(Step)) -> Result<(), SetupError> {
    let pinned = pinned();
    // A loaded driver locks WinDivert64.sys, and the repair swaps the whole folder.
    crate::unload_driver(engine_dir);
    let archive = engine_dir.with_extension("zip");
    let r = download(&pinned, &archive, on_step).and_then(|()| {
        on_step(Step::Checking);
        install_from_archive(&archive, &pinned, engine_dir)
    });
    let _ = fs::remove_file(&archive);
    r
}

fn download(pinned: &Pinned, archive: &Path, on_step: &mut dyn FnMut(Step)) -> Result<(), SetupError> {
    let dir = archive.parent().expect("engine dir has a parent");
    fs::create_dir_all(dir).map_err(|_| SetupError::Download)?;
    let mut child = system32("curl.exe")
        .args(["-L", "-f", "-s", "-o"])
        .arg(archive)
        .arg(&pinned.url)
        .spawn()
        .map_err(|_| SetupError::Download)?;
    loop {
        let done = fs::metadata(archive).map_or(0, |m| m.len());
        on_step(Step::Downloading {
            done,
            total: pinned.size,
        });
        match child.try_wait() {
            Ok(Some(s)) if s.success() => return Ok(()),
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(250)),
            _ => return Err(SetupError::Download),
        }
    }
}

fn install_from_archive(archive: &Path, pinned: &Pinned, engine_dir: &Path) -> Result<(), SetupError> {
    if sha256(archive).ok().as_deref() != Some(pinned.sha256.as_str()) {
        return Err(SetupError::Damaged);
    }
    let staging = engine_dir.with_extension("new");
    let _ = fs::remove_dir_all(&staging);
    let r = unpack_and_move(archive, pinned, &staging, engine_dir);
    let _ = fs::remove_dir_all(&staging);
    r
}

/// Unpacks into `staging/raw`, checks, builds the whole engine folder in `staging/engine`, then swaps it in,
/// so a failure at any step leaves the old folder as it was.
fn unpack_and_move(archive: &Path, pinned: &Pinned, staging: &Path, engine_dir: &Path) -> Result<(), SetupError> {
    let (raw, new) = (staging.join("raw"), staging.join("engine"));
    fs::create_dir_all(&raw).map_err(|_| SetupError::Download)?;
    let _ = system32("tar.exe")
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(&raw)
        .args(pinned.file.iter().map(|f| &f.src))
        .status();
    check(&raw, pinned, |f| &f.src)?;
    for f in &pinned.file {
        let to = new.join(&f.dest);
        fs::create_dir_all(to.parent().expect("dest has a parent"))
            .and_then(|()| fs::rename(raw.join(&f.src), &to))
            .map_err(|_| antivirus(f))?;
    }
    write_vendored(&new).map_err(|_| SetupError::Download)?;
    let old = engine_dir.with_extension("old");
    let _ = fs::remove_dir_all(&old);
    // A running winws2 locks the folder: the caller stops the engine first.
    let locked = || antivirus(&pinned.file[0]);
    if engine_dir.exists() {
        fs::rename(engine_dir, &old).map_err(|_| locked())?;
    }
    if fs::rename(&new, engine_dir).is_err() {
        let _ = fs::rename(&old, engine_dir);
        return Err(locked());
    }
    let _ = fs::remove_dir_all(&old);
    Ok(())
}

/// Writes the blobs shipped inside the app and creates `lists\`. Called at setup and before every engine start,
/// so the blobs on disk always match the exe's copies (anti-goal: no unmatched blob runs).
pub fn write_vendored(engine_dir: &Path) -> io::Result<()> {
    fs::create_dir_all(engine_dir.join("lists"))?;
    for (rel, bytes) in raasta_core::catalogue::VENDORED {
        let path = engine_dir.join(rel);
        if fs::read(&path).ok().as_deref() != Some(*bytes) {
            fs::create_dir_all(path.parent().expect("blob has a parent"))?;
            fs::write(&path, bytes)?;
        }
    }
    Ok(())
}

/// Re-hashes the installed engine files; call before every engine start (anti-goal: no unmatched file runs).
pub fn verify_installed(engine_dir: &Path) -> Result<(), SetupError> {
    check(engine_dir, &pinned(), |f| &f.dest)
}

fn check(root: &Path, pinned: &Pinned, path: fn(&PinnedFile) -> &str) -> Result<(), SetupError> {
    for f in &pinned.file {
        if sha256(&root.join(path(f))).map_err(|_| antivirus(f))? != f.sha256 {
            return Err(SetupError::Damaged);
        }
    }
    Ok(())
}

fn antivirus(f: &PinnedFile) -> SetupError {
    SetupError::Antivirus { file: f.dest.clone() }
}

fn sha256(path: &Path) -> io::Result<String> {
    let mut h = Sha256::new();
    io::copy(&mut fs::File::open(path)?, &mut h)?;
    Ok(format!("{:x}", h.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("raasta-dl-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A zip holding `pkg/bin/winws2.exe` and `pkg/lua/zapret-lib.lua`, and the `Pinned` that matches it.
    fn archive(root: &Path) -> (PathBuf, Pinned) {
        let files = [
            ("pkg/bin/winws2.exe", "bin/winws2.exe", "exe"),
            ("pkg/lua/zapret-lib.lua", "lua/zapret-lib.lua", "lua"),
        ];
        let src = root.join("src");
        let mut file = Vec::new();
        for (path, dest, body) in files {
            let p = src.join(path);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, body).unwrap();
            file.push(PinnedFile {
                src: path.into(),
                dest: dest.into(),
                sha256: sha256(&p).unwrap(),
            });
        }
        let zip = root.join("x.zip");
        let ok = system32("tar.exe")
            .arg("-a")
            .arg("-cf")
            .arg(&zip)
            .arg("-C")
            .arg(&src)
            .arg("pkg")
            .status()
            .unwrap();
        assert!(ok.success());
        let pinned = Pinned {
            url: String::new(),
            size: 0,
            sha256: sha256(&zip).unwrap(),
            file,
        };
        (zip, pinned)
    }

    fn snapshot(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut out = Vec::new();
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                out.push((p.clone(), Vec::new()));
                out.extend(snapshot(&p));
            } else {
                out.push((p.clone(), fs::read(&p).unwrap()));
            }
        }
        out.sort();
        out
    }

    #[test]
    fn shipped_pinned_parses() {
        let p = pinned();
        assert_eq!(p.file.len(), 10);
        assert!(p.file.iter().any(|f| f.dest == "bin/cygwin1.dll"));
    }

    #[test]
    fn correct_archive_installs_into_the_pinned_layout() {
        let root = temp("ok");
        let (zip, pinned) = archive(&root);
        let engine = root.join("engine");
        install_from_archive(&zip, &pinned, &engine).unwrap();
        assert_eq!(fs::read_to_string(engine.join("bin/winws2.exe")).unwrap(), "exe");
        assert_eq!(fs::read_to_string(engine.join("lua/zapret-lib.lua")).unwrap(), "lua");
        assert_eq!(check(&engine, &pinned, |f| &f.dest), Ok(()));
        assert!(engine.join("lists").is_dir());
        let (blob, bytes) = raasta_core::catalogue::VENDORED[0];
        assert_eq!(fs::read(engine.join(blob)).unwrap(), bytes);
        assert!(!engine.with_extension("new").exists() && !engine.with_extension("old").exists());
        fs::remove_file(engine.join("lua/zapret-lib.lua")).unwrap();
        let gone = SetupError::Antivirus {
            file: "lua/zapret-lib.lua".into(),
        };
        assert_eq!(check(&engine, &pinned, |f| &f.dest), Err(gone));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn hash_mismatch_refuses_and_leaves_engine_dir_unchanged() {
        let root = temp("bad");
        let (zip, mut pinned) = archive(&root);
        let engine = root.join("engine");
        fs::create_dir_all(engine.join("bin")).unwrap();
        fs::write(engine.join("bin/winws2.exe"), "old").unwrap();
        let before = snapshot(&engine);

        pinned.file[1].sha256 = "0".repeat(64);
        assert_eq!(install_from_archive(&zip, &pinned, &engine), Err(SetupError::Damaged));
        assert_eq!(snapshot(&engine), before);

        pinned.sha256 = "0".repeat(64);
        assert_eq!(install_from_archive(&zip, &pinned, &engine), Err(SetupError::Damaged));
        assert_eq!(snapshot(&engine), before);
        assert!(!engine.with_extension("new").exists());
        let _ = fs::remove_dir_all(&root);
    }
}
