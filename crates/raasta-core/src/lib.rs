//! Raasta's shared types and pure logic. No I/O beyond reading and writing its own TOML files.

pub mod catalogue;
pub mod chain;
pub mod config;
pub mod domains;
pub mod rank;
pub mod state;
pub mod verdict;

pub use verdict::{opens, verdicts, Verdict};

use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;

/// A catalogue entry with its placeholders already filled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Strategy {
    pub id: String,
    pub name: String,
    pub group: String,
    pub engine: EngineKind,
    pub args: Vec<String>,
}

/// D0: zapret2 only. v1 `winws` can be added back as a variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EngineKind {
    Winws2,
}

/// What one probe of one site found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Any HTTP response, 403 included (CloudFront answers 403 to rapid requests).
    Through { code: u16, tls_ms: u32 },
    /// TCP connected, then the connection was cut (curl transport error, e.g. exit 35).
    Blocked { curl_exit: i32 },
    /// A DoH answer that differs from the system resolver's.
    DnsSpoofed,
    /// No TCP connection at all.
    Unreachable,
}

impl Outcome {
    pub fn is_through(&self) -> bool {
        matches!(self, Outcome::Through { .. })
    }
}

pub trait Prober: Sync {
    fn probe(&self, site: &str) -> Outcome;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    /// The engine process ended within 1 s of starting (bad arguments, missing driver, antivirus).
    ExitedEarly { code: Option<i32> },
    /// Another `winws`/`winws2` is running: (name, PID).
    Foreign(Vec<(String, u32)>),
    /// Spawning, the Job Object, or ending a process failed.
    Os(String),
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EngineError::ExitedEarly { code } => write!(f, "engine exited early (code {code:?})"),
            EngineError::Foreign(list) => write!(f, "foreign engine running: {list:?}"),
            EngineError::Os(msg) => f.write_str(msg),
        }
    }
}

pub trait Engine {
    /// Start `s`, replacing whatever runs. Err if it exits within 1 s.
    fn start(&mut self, s: &Strategy) -> Result<(), EngineError>;
    fn stop(&mut self);
    /// Other `winws`/`winws2` processes not started by Raasta: (name, PID).
    fn foreign(&self) -> Vec<(String, u32)>;
    /// "Stop it for me" (A13).
    fn end_foreign(&self) -> Result<(), EngineError>;
}

/// One strategy's ranking result, stored in `state.toml` (A8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankResult {
    pub id: String,
    pub ranked_at: String,
    pub through: u32,
    pub total: u32,
    pub failed_sites: Vec<String>,
    pub median_tls_ms: u32,
    pub pass: bool,
    /// False when the engine exited early: sorted last and never chosen.
    pub valid: bool,
}

/// Write `bytes` to a temp file next to `path`, then rename it over `path`.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}
