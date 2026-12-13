//! Highest-privileges logon task via schtasks (A10, D3). Task `autostart-installer`.
//!
//! The task is registered from XML, not `/SC ONLOGON /RL HIGHEST`: schtasks' own defaults stop a task after 72 hours,
//! don't start it on battery, stop it when the laptop unplugs, and run it below normal priority (which `winws2`
//! inherits).

use std::ffi::OsString;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{fs, io};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const TASK: &str = "Raasta";

/// Creates or replaces the `Raasta` logon task, running `"<exe>" --tray` elevated. Needs an elevated caller.
pub fn enable(exe: &Path) -> io::Result<()> {
    let user = match (std::env::var("USERDOMAIN"), std::env::var("USERNAME")) {
        (Ok(d), Ok(u)) => Some(format!("{d}\\{u}")),
        _ => None,
    };
    let xml = task_xml(&exe.to_string_lossy(), user.as_deref());
    // In the admin-only data folder, not %TEMP%: a normal program could swap a temp file before schtasks reads it.
    let file = raasta_core::config::data_dir().join("task.xml");
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(xml.encode_utf16().flat_map(u16::to_le_bytes));
    fs::write(&file, bytes)?;
    let r = schtasks(&create_args(&file));
    let _ = fs::remove_file(&file);
    r
}

/// Deletes the `Raasta` logon task. A task that doesn't exist counts as success.
pub fn disable() -> io::Result<()> {
    match schtasks(&["/Delete".into(), "/F".into(), "/TN".into(), TASK.into()]) {
        Err(_) if schtasks(&["/Query".into(), "/TN".into(), TASK.into()]).is_err() => Ok(()),
        r => r,
    }
}

fn schtasks(args: &[OsString]) -> io::Result<()> {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let out = Command::new(PathBuf::from(root).join("System32").join("schtasks.exe"))
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "schtasks: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )))
    }
}

fn create_args(xml: &Path) -> Vec<OsString> {
    let mut args: Vec<OsString> = ["/Create", "/F", "/TN", TASK, "/XML"]
        .into_iter()
        .map(Into::into)
        .collect();
    args.push(xml.into());
    args
}

/// The task: at this user's logon (any user's if unknown), highest run level, no time limit, on battery too,
/// normal priority.
fn task_xml(exe: &str, user: Option<&str>) -> String {
    let user = user.map_or(String::new(), |u| format!("<UserId>{}</UserId>", escape(u)));
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <Triggers><LogonTrigger><Enabled>true</Enabled>{user}</LogonTrigger></Triggers>
  <Principals><Principal id="Author"><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>5</Priority>
  </Settings>
  <Actions Context="Author"><Exec><Command>{}</Command><Arguments>--tray</Arguments></Exec></Actions>
</Task>
"#,
        escape(exe)
    )
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_runs_exe_with_tray_at_logon() {
        let xml = task_xml(r"C:\Program Files\Raasta\raasta.exe", Some(r"PC\Saad"));
        assert!(xml.contains(r"<Command>C:\Program Files\Raasta\raasta.exe</Command>"));
        assert!(xml.contains("<Arguments>--tray</Arguments>"));
        assert!(xml.contains(r"<LogonTrigger><Enabled>true</Enabled><UserId>PC\Saad</UserId></LogonTrigger>"));
        assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert!(xml.contains("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"));
        assert!(xml.contains("<StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>"));
    }

    #[test]
    fn xml_escapes_and_trigger_without_user() {
        let xml = task_xml(r"D:\A & B <x>\raasta.exe", None);
        assert!(xml.contains(r"<Command>D:\A &amp; B &lt;x&gt;\raasta.exe</Command>"));
        assert!(xml.contains("<LogonTrigger><Enabled>true</Enabled></LogonTrigger>"));
    }

    #[test]
    fn create_args_keep_a_path_with_spaces_whole() {
        let args = create_args(Path::new(r"C:\Users\A B\Temp\raasta-task-1.xml"));
        let args: Vec<_> = args.iter().map(|a| a.to_str().unwrap()).collect();
        assert_eq!(
            args,
            [
                "/Create",
                "/F",
                "/TN",
                "Raasta",
                "/XML",
                r"C:\Users\A B\Temp\raasta-task-1.xml"
            ]
        );
    }
}
