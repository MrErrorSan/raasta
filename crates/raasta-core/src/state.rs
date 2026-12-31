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
    /// ISO date of the last finished ranking (a cancelled one leaves it, QS6).
    pub last_rank: Option<String>,
    /// The method Raasta last landed on: Connect starts it until a full ranking finishes (QS5).
    pub method: Option<String>,
    /// Each test site, from the last check made with no bypass running.
    pub baseline: BTreeMap<String, Baseline>,
    pub result: Vec<RankResult>,
    /// The quick start found a method: set up, though never ranked (QS5).
    pub quick_start: bool,
    /// ISO date of the last launch or Connect, for the reminder (QS6).
    pub last_used: Option<String>,
    /// Restart now was pressed to update, and whether Raasta was on then. Only the start after that uses it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restarted: Option<bool>,
}

impl State {
    /// `None` when the file is absent: never set up, which shows the driver notice.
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

    /// Ranked or quick-started: the driver notice doesn't come back, and nothing ranks at launch.
    pub fn set_up(&self) -> bool {
        self.last_rank.is_some() || self.quick_start
    }
}

/// Whether the Find button's dot shows (QS6). `remind`: `Some(0)` always, `None` never,
/// `Some(n)` when never ranked or Raasta wasn't used in the last `n` days. Dates are ISO (`YYYY-MM-DD`).
pub fn remind_due(remind: Option<u32>, last_rank: Option<&str>, last_used: Option<&str>, today: &str) -> bool {
    match remind {
        None => false,
        Some(0) => true,
        Some(n) => {
            last_rank.is_none()
                || match (last_used.and_then(day), day(today)) {
                    (Some(used), Some(today)) => today - used >= i64::from(n),
                    _ => true,
                }
        }
    }
}

/// Days since 1970-01-01 of an ISO date (Hinnant's days-from-civil). `None` if it isn't one.
fn day(iso: &str) -> Option<i64> {
    let mut parts = iso.get(..10)?.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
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
        assert_eq!(State::load(&path), Some(s.clone()));
        s.quick_start = true;
        s.last_used = Some("2026-12-14".into());
        s.save(&path).unwrap();
        assert_eq!(State::load(&path), Some(s));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn quick_start_without_ranking_is_set_up_else_the_driver_notice_and_a_ranking_come_back_at_launch() {
        let mut s = State::default();
        assert!(!s.set_up());
        s.quick_start = true;
        assert!(s.set_up());
        let ranked = State {
            last_rank: Some("2026-12-13".into()),
            ..State::default()
        };
        assert!(ranked.set_up());
    }

    #[test]
    fn remind_due_follows_the_setting_and_counts_days_else_the_dot_nags_or_never_shows() {
        let r = Some("2026-12-01");
        assert!(remind_due(Some(0), r, Some("2026-12-14"), "2026-12-14"));
        assert!(!remind_due(None, None, None, "2026-12-14"));
        // Never ranked (after a quick start): due.
        assert!(remind_due(Some(15), None, Some("2026-12-14"), "2026-12-14"));
        assert!(remind_due(Some(15), r, None, "2026-12-14"));
        assert!(!remind_due(Some(15), r, Some("2026-11-30"), "2026-12-14"));
        assert!(remind_due(Some(15), r, Some("2026-11-29"), "2026-12-14"));
        // Across a year end and a leap day.
        assert!(!remind_due(Some(7), r, Some("2027-12-26"), "2028-01-01"));
        assert!(remind_due(Some(7), r, Some("2028-02-23"), "2028-03-01"));
        assert!(!remind_due(Some(7), r, Some("2028-02-24"), "2028-03-01"));
        assert_eq!(day("1970-01-01"), Some(0));
        assert_eq!(day("not a date"), None);
    }
}
