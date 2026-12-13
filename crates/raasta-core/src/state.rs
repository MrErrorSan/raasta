//! `%ProgramData%\Raasta\state.toml`: ranking results (A8) and the last no-bypass baseline.

use crate::RankResult;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Baseline {
    Blocked,
    Open,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// ISO date of the last finished or cancelled ranking.
    pub last_rank: Option<String>,
    /// Each test site, from the last check made with no bypass running.
    pub baseline: BTreeMap<String, Baseline>,
    pub result: Vec<RankResult>,
}

impl State {
    /// `None` when the file is absent: never ranked, which triggers the first-start ranking.
    pub fn load(path: &Path) -> Option<State> {
        let text = std::fs::read_to_string(path).ok()?;
        Some(toml::from_str(&text).unwrap_or_default())
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string(self).map_err(std::io::Error::other)?;
        crate::write_atomic(path, text.as_bytes())
    }

    /// Replace or add one strategy's result (saved after each strategy during ranking).
    pub fn put(&mut self, r: RankResult) {
        match self.result.iter_mut().find(|x| x.id == r.id) {
            Some(x) => *x = r,
            None => self.result.push(r),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_means_never_ranked_and_results_round_trip() {
        let dir = std::env::temp_dir().join(format!("raasta-state-{}", std::process::id()));
        let path = dir.join("state.toml");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(State::load(&path).is_none());
        let mut s = State::default();
        s.baseline.insert("x.com".into(), Baseline::Blocked);
        s.put(RankResult {
            id: "ptcl-1".into(),
            ranked_at: "2026-12-13".into(),
            through: 8,
            total: 8,
            failed_sites: vec![],
            median_tls_ms: 182,
            pass: true,
            valid: true,
        });
        s.save(&path).unwrap();
        assert_eq!(State::load(&path), Some(s));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
