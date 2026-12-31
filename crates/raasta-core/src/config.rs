//! `%ProgramData%\Raasta\config.toml` (spec "Files on disk").

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// The trick runs on all port 80/443 traffic except `sites_except` (A14 default).
    #[default]
    AllExcept,
    /// The trick runs only on `sites_only` plus the blocked test sites.
    Only,
}

/// D-l: six guards that open in Pakistan, then two blocked sites that prove the bypass works.
pub const DEFAULT_TEST_SITES: [&str; 8] = [
    "www.google.com",
    "www.youtube.com",
    "discord.com",
    "x.com",
    "www.wikipedia.org",
    "archlinux.org",
    "www.deviantart.com",
    "proton.me",
];
pub const UI_SCALES: [f32; 5] = [0.9, 1.0, 1.1, 1.25, 1.5];
/// "Check every" (D-j); 60 is the default.
pub const CHECK_MINUTES: [u32; 5] = [15, 30, 60, 120, 180];
/// "Remind me to find the best method" (QS6): always, after 7, 15 (default) or 30 days, never.
pub const REMIND_DAYS: [Option<u32>; 5] = [Some(0), Some(7), Some(15), Some(30), None];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub test_sites: Vec<String>,
    pub mode: Mode,
    pub sites_except: Vec<String>,
    pub sites_only: Vec<String>,
    pub fallback: bool,
    pub check_minutes: u32,
    pub pinned: Option<String>,
    pub start_with_windows: bool,
    pub was_connected: bool,
    pub ui_scale: f32,
    /// Stored as a number of days or `"never"` (TOML has no null).
    #[serde(with = "remind")]
    pub remind_days: Option<u32>,
    /// "Use the Windows accent colour" (D-c); crimson when false.
    pub system_accent: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            test_sites: DEFAULT_TEST_SITES.iter().map(|s| s.to_string()).collect(),
            mode: Mode::AllExcept,
            sites_except: Vec::new(),
            sites_only: Vec::new(),
            fallback: true,
            check_minutes: 60,
            pinned: None,
            start_with_windows: false,
            was_connected: false,
            ui_scale: 1.0,
            remind_days: Some(15),
            system_accent: false,
        }
    }
}

impl Config {
    /// A missing or unreadable file gives the defaults; a value not on offer falls back to its default.
    pub fn load(path: &Path) -> Config {
        let mut c: Config = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_default();
        if !UI_SCALES.contains(&c.ui_scale) {
            c.ui_scale = 1.0;
        }
        if !CHECK_MINUTES.contains(&c.check_minutes) {
            c.check_minutes = 60;
        }
        if !REMIND_DAYS.contains(&c.remind_days) {
            c.remind_days = Some(15);
        }
        c
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string(self).map_err(std::io::Error::other)?;
        crate::write_atomic(path, text.as_bytes())
    }
}

/// `%ProgramData%\Raasta`: not AppData, so a non-elevated program can't rewrite what the elevated app runs.
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("ProgramData").unwrap_or_else(|| "C:\\ProgramData".into());
    PathBuf::from(base).join("Raasta")
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.toml")
}

pub fn state_path() -> PathBuf {
    data_dir().join("state.toml")
}

pub fn engine_dir() -> PathBuf {
    data_dir().join("engine")
}

/// `remind_days`: a number of days, or `"never"` for `None`. Anything else reads as an
/// unoffered value, which `Config::load` resets, so one bad value doesn't lose the whole file.
mod remind {
    use serde::{Deserialize, Deserializer, Serializer};

    const NEVER: &str = "never";

    pub fn serialize<S: Serializer>(v: &Option<u32>, s: S) -> Result<S::Ok, S::Error> {
        match v {
            Some(n) => s.serialize_u32(*n),
            None => s.serialize_str(NEVER),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Days(i64),
            Text(String),
            Other(serde::de::IgnoredAny),
        }
        Ok(match Raw::deserialize(d)? {
            Raw::Days(n) => Some(u32::try_from(n).unwrap_or(u32::MAX)),
            Raw::Text(t) if t == NEVER => None,
            Raw::Text(_) | Raw::Other(_) => Some(u32::MAX),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_round_trip_and_missing_file_gives_defaults() {
        let dir = std::env::temp_dir().join(format!("raasta-cfg-{}", std::process::id()));
        let path = dir.join("config.toml");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(Config::load(&path), Config::default());
        let d = Config::default();
        assert_eq!(d.test_sites, DEFAULT_TEST_SITES);
        assert_eq!(d.mode, Mode::AllExcept);
        assert!(d.sites_except.is_empty() && d.sites_only.is_empty());
        d.save(&path).unwrap();
        assert_eq!(Config::load(&path), d);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("mode = \"all_except\""));
        assert!(text.contains("remind_days = 15"));
        assert_eq!((d.check_minutes, d.remind_days, d.system_accent), (60, Some(15), false));
        let never = Config {
            remind_days: None,
            system_accent: true,
            ..Config::default()
        };
        never.save(&path).unwrap();
        assert!(std::fs::read_to_string(&path)
            .unwrap()
            .contains("remind_days = \"never\""));
        assert_eq!(Config::load(&path), never);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn values_not_on_offer_load_as_defaults_and_keep_the_rest_else_an_old_config_checks_every_5_minutes() {
        let dir = std::env::temp_dir().join(format!("raasta-cfg-old-{}", std::process::id()));
        let path = dir.join("config.toml");
        let _ = std::fs::remove_dir_all(&dir);
        for remind in [
            "remind_days = 9",
            "remind_days = \"soon\"",
            "remind_days = -1",
            "remind_days = true",
        ] {
            let text = format!("test_sites = [\"x.com\"]\ncheck_minutes = 5\n{remind}\n");
            crate::write_atomic(&path, text.as_bytes()).unwrap();
            let c = Config::load(&path);
            assert_eq!(c.test_sites, ["x.com"], "{remind}");
            assert_eq!((c.check_minutes, c.remind_days), (60, Some(15)), "{remind}");
        }
        crate::write_atomic(&path, b"remind_days = 0\ncheck_minutes = 180\n").unwrap();
        let c = Config::load(&path);
        assert_eq!((c.check_minutes, c.remind_days), (180, Some(0)));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
