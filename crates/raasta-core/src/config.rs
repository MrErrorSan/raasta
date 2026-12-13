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

pub const DEFAULT_TEST_SITES: [&str; 4] = ["www.deviantart.com", "x.com", "www.youtube.com", "discord.com"];
pub const UI_SCALES: [f32; 5] = [0.9, 1.0, 1.1, 1.25, 1.5];
pub const CHECK_MINUTES: [u32; 4] = [1, 5, 15, 30];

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
}

impl Default for Config {
    fn default() -> Self {
        Config {
            test_sites: DEFAULT_TEST_SITES.iter().map(|s| s.to_string()).collect(),
            mode: Mode::AllExcept,
            sites_except: Vec::new(),
            sites_only: Vec::new(),
            fallback: true,
            check_minutes: 5,
            pinned: None,
            start_with_windows: false,
            was_connected: false,
            ui_scale: 1.0,
        }
    }
}

impl Config {
    /// A missing or unreadable file gives the defaults; a bad `ui_scale` falls back to 1.0.
    pub fn load(path: &Path) -> Config {
        let mut c: Config = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_default();
        if !UI_SCALES.contains(&c.ui_scale) {
            c.ui_scale = 1.0;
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
        let _ = std::fs::remove_dir_all(&dir);
    }
}
