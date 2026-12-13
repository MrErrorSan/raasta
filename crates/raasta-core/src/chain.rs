//! The connection state machine and fallback walk, pure, driven by events (A1, A5, A6). Task `controller`.
//!
//! The controller starts the strategy an event returns (`Some(id)`), probes, and feeds the outcomes back to `check`.

use crate::Outcome;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Conn {
    #[default]
    Off,
    Connecting,
    FallingBack,
    Connected,
    SomeFail,
    Switched,
    Trouble {
        all_failing: bool,
    },
    NoInternet,
    /// Connected with no test sites: "On", never checked (A7).
    Unchecked,
}

#[derive(Default)]
pub struct Chain {
    pub state: Conn,
    /// The last ranking in rank order: (id, passed). Invalid strategies left out.
    pub ranked: Vec<(String, bool)>,
    pub tests: Vec<String>,
    /// Never auto-replaced (A8).
    pub pinned: Option<String>,
    pub fallback: bool,
    pub current: Option<String>,
    /// Failed since the last ranking, with the test sites they missed: sorted after the passing ones (A5).
    pub demoted: Vec<(String, Vec<String>)>,
    /// Test sites that don't get through now.
    pub failing: Vec<String>,
    misses: BTreeMap<String, u32>,
    walk: Vec<String>,
    from_connect: bool,
}

impl Chain {
    pub fn is_demoted(&self, id: &str) -> bool {
        self.demoted.iter().any(|(d, _)| d == id)
    }

    /// Rank order with demoted methods after the passing ones.
    pub fn order(&self) -> Vec<&str> {
        let mut v: Vec<&(String, bool)> = self.ranked.iter().collect();
        v.sort_by_key(|(id, pass)| !pass || self.is_demoted(id));
        v.into_iter().map(|(id, _)| id.as_str()).collect()
    }

    /// A new ranking: demotions end.
    pub fn set_ranking(&mut self, ranked: Vec<(String, bool)>) {
        self.ranked = ranked;
        self.demoted.clear();
    }

    /// The strategy Connect starts: the pinned one, else `prefer`, else the top-ranked.
    pub fn connect(&mut self, prefer: Option<&str>) -> Option<String> {
        let id = self
            .pinned
            .clone()
            .or(prefer.map(String::from))
            .or_else(|| self.order().first().map(|s| s.to_string()))?;
        self.current = Some(id.clone());
        self.misses.clear();
        self.failing.clear();
        self.walk.clear();
        self.state = Conn::Connecting;
        Some(id)
    }

    pub fn disconnect(&mut self) {
        self.state = Conn::Off;
        self.failing.clear();
        self.walk.clear();
    }

    /// One round of probes. While connecting or walking one miss fails a site; after that, two in a row (A6).
    /// A connect check probes every test site (A1), a health round only the blocked ones.
    /// Only test sites count; every probe Unreachable is No internet: no switch, nothing demoted.
    pub fn check(&mut self, outcomes: &[(String, Outcome)]) -> Option<String> {
        if self.state == Conn::Off {
            return None;
        }
        if self.tests.is_empty() {
            self.state = Conn::Unchecked;
            return None;
        }
        if !outcomes.is_empty() && outcomes.iter().all(|(_, o)| *o == Outcome::Unreachable) {
            self.state = Conn::NoInternet;
            self.walk.clear();
            return None;
        }
        let one_round = matches!(self.state, Conn::Connecting | Conn::FallingBack);
        if !one_round {
            // A health round probes only the blocked test sites (A6): a site it leaves out has no misses.
            self.misses.retain(|site, _| outcomes.iter().any(|(s, _)| s == site));
        }
        for (site, o) in outcomes.iter().filter(|(s, _)| self.tests.contains(s)) {
            let m = self.misses.entry(site.clone()).or_default();
            *m = match (o.is_through(), one_round) {
                (true, _) => 0,
                (false, true) => 2,
                (false, false) => *m + 1,
            };
        }
        self.failing = (self.tests.iter())
            .filter(|t| self.misses.get(*t).is_some_and(|m| *m >= 2))
            .cloned()
            .collect();
        if self.failing.is_empty() {
            self.state = match self.state {
                Conn::FallingBack | Conn::Switched => Conn::Switched,
                _ => Conn::Connected,
            };
            return None;
        }
        match self.state {
            Conn::SomeFail | Conn::Trouble { .. } | Conn::Unchecked => None,
            _ => self.fail(),
        }
    }

    /// The engine exited at once: the method opens nothing.
    pub fn start_failed(&mut self) -> Option<String> {
        if self.state == Conn::Unchecked {
            self.state = Conn::Connecting;
        }
        self.failing = self.tests.clone();
        self.fail()
    }

    /// "Try the next method" (Trouble, switching off): the walk, asked for by the user.
    pub fn try_next(&mut self) -> Option<String> {
        let cur = self.current.clone()?;
        self.from_connect = false;
        self.walk = self.candidates(&cur);
        self.demote(&cur);
        self.step()
    }

    fn fail(&mut self) -> Option<String> {
        let cur = self.current.clone()?;
        match self.state {
            Conn::FallingBack => {}
            s if self.pinned.is_some() || !self.fallback => {
                self.state = if s == Conn::Connecting {
                    Conn::SomeFail
                } else {
                    Conn::Trouble { all_failing: false }
                };
                return None;
            }
            s => {
                self.from_connect = s == Conn::Connecting;
                self.walk = self.candidates(&cur);
            }
        }
        self.demote(&cur);
        self.step()
    }

    /// Passing strategies after `cur`, then wrapping to the ones before it; demoted ones last.
    fn candidates(&self, cur: &str) -> Vec<String> {
        let passing: Vec<&str> = (self.order().into_iter())
            .filter(|id| self.ranked.iter().any(|(r, p)| r == id && *p))
            .collect();
        let i = passing.iter().position(|id| *id == cur).map_or(0, |i| i + 1);
        let mut v: Vec<String> = (passing[i..].iter().chain(&passing[..i]))
            .filter(|id| **id != cur)
            .map(|s| s.to_string())
            .collect();
        v.sort_by_key(|id| self.is_demoted(id));
        v
    }

    fn demote(&mut self, id: &str) {
        if !self.is_demoted(id) {
            self.demoted.push((id.to_string(), self.failing.clone()));
        }
    }

    /// The next candidate, or: none passes. In Trouble the last method keeps running (A5).
    fn step(&mut self) -> Option<String> {
        if self.walk.is_empty() {
            self.state = if self.from_connect {
                Conn::SomeFail
            } else {
                Conn::Trouble { all_failing: true }
            };
            return None;
        }
        let next = self.walk.remove(0);
        self.current = Some(next.clone());
        self.state = Conn::FallingBack;
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: Outcome = Outcome::Through { code: 200, tls_ms: 100 };
    const B: Outcome = Outcome::Blocked { curl_exit: 35 };
    const U: Outcome = Outcome::Unreachable;

    /// Ranked a, b, c, d passing, e failing; test sites x.com and da; connected on `a`.
    fn connected() -> Chain {
        let mut c = Chain {
            ranked: ["a", "b", "c", "d"].iter().map(|s| (s.to_string(), true)).collect(),
            tests: vec!["x.com".into(), "da".into()],
            fallback: true,
            ..Chain::default()
        };
        c.ranked.push(("e".into(), false));
        assert_eq!(c.connect(None).as_deref(), Some("a"));
        assert_eq!(c.check(&round(T, T)), None);
        assert_eq!(c.state, Conn::Connected);
        c
    }

    fn round(x: Outcome, da: Outcome) -> Vec<(String, Outcome)> {
        vec![("x.com".into(), x), ("da".into(), da)]
    }

    #[test]
    fn chain_all_unreachable_is_no_internet_with_no_switch_else_an_outage_burns_through_the_ranking() {
        let mut c = connected();
        for _ in 0..3 {
            assert_eq!(c.check(&round(U, U)), None);
        }
        assert_eq!(c.state, Conn::NoInternet);
        assert_eq!(c.current.as_deref(), Some("a"));
        assert!(c.demoted.is_empty());
        assert_eq!(c.check(&round(T, T)), None);
        assert_eq!(c.state, Conn::Connected);
    }

    #[test]
    fn chain_a_failing_listed_site_never_triggers_fallback_else_one_dead_site_switches_methods() {
        let mut c = connected();
        let mut probes = round(T, T);
        probes.push(("nadra.gov.pk".into(), B));
        for _ in 0..3 {
            assert_eq!(c.check(&probes), None);
        }
        assert_eq!(c.state, Conn::Connected);
    }

    #[test]
    fn chain_a_health_round_clears_a_site_it_does_not_probe_else_an_open_site_keeps_some_fail_forever() {
        let mut c = connected();
        c.pinned = Some("a".into());
        c.connect(None);
        assert_eq!(c.check(&round(T, B)), None);
        assert_eq!(c.state, Conn::SomeFail);
        // da opened without Raasta: health rounds probe only x.com.
        assert_eq!(c.check(&[("x.com".into(), T)]), None);
        assert_eq!(c.state, Conn::Connected);
        assert!(c.failing.is_empty());
    }

    #[test]
    fn chain_one_miss_is_ok_two_in_a_row_fail_else_a_blip_switches_methods() {
        let mut c = connected();
        assert_eq!(c.check(&round(T, B)), None);
        assert_eq!(c.state, Conn::Connected);
        assert_eq!(c.check(&round(T, T)), None);
        assert_eq!(c.check(&round(T, B)), None);
        assert_eq!(c.check(&round(T, B)).as_deref(), Some("b"));
        assert_eq!(c.state, Conn::FallingBack);
        assert_eq!(c.failing, vec!["da".to_string()]);
    }

    #[test]
    fn chain_walk_lands_on_the_first_passing_after_current_and_wraps_else_fallback_retries_the_same_methods() {
        let mut c = connected();
        assert_eq!(c.connect(Some("c")).as_deref(), Some("c"));
        assert_eq!(c.check(&round(B, T)).as_deref(), Some("d"));
        // d fails too: wrap to a and b, never the failing e or c again.
        assert_eq!(c.check(&round(B, T)).as_deref(), Some("a"));
        assert_eq!(c.check(&round(T, T)), None);
        assert_eq!(c.state, Conn::Switched);
        assert_eq!(c.current.as_deref(), Some("a"));
    }

    #[test]
    fn chain_demoted_sorts_after_passing_until_the_next_ranking_else_fallback_keeps_coming_back_to_it() {
        let mut c = connected();
        c.check(&round(B, T));
        assert_eq!(c.check(&round(B, T)).as_deref(), Some("b"));
        c.check(&round(T, T));
        assert_eq!(c.order(), ["b", "c", "d", "a", "e"]);
        assert_eq!(c.demoted, vec![("a".to_string(), vec!["x.com".to_string()])]);
        c.disconnect();
        assert_eq!(c.connect(None).as_deref(), Some("b"));
        c.set_ranking(c.ranked.clone());
        assert_eq!(c.order(), ["a", "b", "c", "d", "e"]);
    }

    #[test]
    fn chain_fallback_off_goes_to_trouble_with_no_change_else_raasta_switches_against_the_users_choice() {
        let mut c = connected();
        c.fallback = false;
        c.check(&round(B, T));
        assert_eq!(c.check(&round(B, T)), None);
        assert_eq!(c.state, Conn::Trouble { all_failing: false });
        assert_eq!(c.current.as_deref(), Some("a"));
        assert!(c.demoted.is_empty());
        assert_eq!(c.try_next().as_deref(), Some("b"));
    }

    #[test]
    fn chain_all_failing_is_trouble_with_the_last_method_kept_else_raasta_loops_or_turns_off() {
        let mut c = connected();
        c.check(&round(B, B));
        let mut started = vec![c.check(&round(B, B)).unwrap()];
        while let Some(id) = c.check(&round(B, B)) {
            started.push(id);
        }
        assert_eq!(started, ["b", "c", "d"]);
        assert_eq!(c.state, Conn::Trouble { all_failing: true });
        assert_eq!(c.current.as_deref(), Some("d"));
        assert_eq!(c.failing.len(), 2);
    }

    #[test]
    fn chain_pinned_is_never_auto_replaced_else_picking_a_method_means_nothing() {
        let mut c = connected();
        c.pinned = Some("e".into());
        assert_eq!(c.connect(None).as_deref(), Some("e"));
        assert_eq!(c.check(&round(B, T)), None);
        assert_eq!(c.state, Conn::SomeFail);
        for _ in 0..3 {
            assert_eq!(c.check(&round(B, T)), None);
        }
        assert_eq!(c.start_failed(), None);
        assert_eq!(c.current.as_deref(), Some("e"));
        c.state = Conn::Connected;
        c.check(&round(B, T));
        assert_eq!(c.check(&round(B, T)), None);
        assert_eq!(c.state, Conn::Trouble { all_failing: false });
    }
}
