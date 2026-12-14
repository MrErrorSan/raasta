//! The ranking loop over `&mut dyn Engine` and `&dyn Prober` (A7). Task `scan`.

use raasta_core::{rank, Engine, Outcome, Prober, RankResult, Strategy};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Probe rounds per method and per health check: a site opens in 2 of 3 (D-j).
pub const ROUNDS: usize = 3;

pub struct Ranking<'a> {
    pub strategies: &'a [Strategy],
    pub sites: &'a [String],
    /// Restarted at the end, finished or cancelled (Raasta returns to the state it was in).
    pub previous: Option<&'a Strategy>,
    /// Wait after `start` before probing: 2 s in the app.
    pub settle: Duration,
    /// ISO date stored in each result.
    pub ranked_at: &'a str,
}

pub enum Progress<'a> {
    /// One probe per test site with no bypass running: save it as `[baseline]`.
    Baseline(&'a [(String, Outcome)]),
    /// After each strategy: save it to `state.toml`. `done` counts from 1.
    Result {
        done: usize,
        total: usize,
        name: &'a str,
        result: &'a RankResult,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum End {
    Done,
    Cancelled,
    NoTestSites,
    NoBypassNeeded,
    /// Every baseline probe got no connection: nothing is ranked, so saved results aren't overwritten (A6).
    NoInternet,
    /// A foreign `winws`/`winws2` (name, PID): aborted, our engine stopped, nothing restarted (A13).
    Foreign(Vec<(String, u32)>),
}

pub fn run(
    r: &Ranking,
    engine: &mut dyn Engine,
    prober: &dyn Prober,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(Progress),
) -> End {
    if r.sites.is_empty() {
        return End::NoTestSites;
    }
    let foreign = engine.foreign();
    engine.stop();
    if !foreign.is_empty() {
        return End::Foreign(foreign);
    }
    let baseline = round(prober, r.sites);
    progress(Progress::Baseline(&baseline));
    if baseline.iter().all(|(_, o)| *o == Outcome::Unreachable) {
        restore(r, engine);
        return End::NoInternet;
    }
    if baseline.iter().all(|(_, o)| o.is_through()) {
        restore(r, engine);
        return End::NoBypassNeeded;
    }
    for (i, s) in r.strategies.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            restore(r, engine);
            return End::Cancelled;
        }
        let foreign = engine.foreign();
        if !foreign.is_empty() {
            engine.stop();
            return End::Foreign(foreign);
        }
        let result = match engine.start(s) {
            Ok(()) => {
                std::thread::sleep(r.settle);
                let probes: Vec<_> = (0..ROUNDS).flat_map(|_| round(prober, r.sites)).collect();
                engine.stop();
                rank::result(&s.id, r.ranked_at, &probes)
            }
            Err(_) => {
                engine.stop();
                rank::invalid(&s.id, r.ranked_at)
            }
        };
        progress(Progress::Result {
            done: i + 1,
            total: r.strategies.len(),
            name: &s.name,
            result: &result,
        });
    }
    restore(r, engine);
    End::Done
}

fn restore(r: &Ranking, engine: &mut dyn Engine) {
    if let Some(p) = r.previous {
        let _ = engine.start(p);
    }
}

/// One probe per site, all in parallel.
fn round(prober: &dyn Prober, sites: &[String]) -> Vec<(String, Outcome)> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = sites
            .iter()
            .map(|s| scope.spawn(move || (s.clone(), prober.probe(s))))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

pub struct Health {
    pub outcomes: Vec<(String, Outcome)>,
    /// Every probe was `Unreachable` (A6): no fallback, nothing demoted.
    pub no_internet: bool,
}

/// One health check: `ROUNDS` rounds one after another, each in parallel across sites.
pub fn health(prober: &dyn Prober, sites: &[String]) -> Health {
    let outcomes: Vec<_> = (0..ROUNDS).flat_map(|_| round(prober, sites)).collect();
    let no_internet = !outcomes.is_empty() && outcomes.iter().all(|(_, o)| *o == Outcome::Unreachable);
    Health { outcomes, no_internet }
}

#[cfg(test)]
mod tests {
    use super::*;
    use raasta_core::{EngineError, EngineKind};
    use std::sync::{Arc, Mutex};

    const T: Outcome = Outcome::Through { code: 200, tls_ms: 100 };
    const B: Outcome = Outcome::Blocked { curl_exit: 35 };

    type Log = Arc<Mutex<Vec<String>>>;

    /// Shared between the fake engine and prober: the running strategy id and the event log.
    #[derive(Clone, Default)]
    struct World {
        running: Arc<Mutex<Option<String>>>,
        log: Log,
    }

    struct FakeEngine {
        w: World,
        fail: &'static [&'static str],
        foreign_after_starts: Option<usize>,
        starts: usize,
    }

    impl Engine for FakeEngine {
        fn start(&mut self, s: &Strategy) -> Result<(), EngineError> {
            self.starts += 1;
            self.w.log.lock().unwrap().push(format!("start {}", s.id));
            if self.fail.contains(&s.id.as_str()) {
                return Err(EngineError::ExitedEarly { code: Some(1) });
            }
            *self.w.running.lock().unwrap() = Some(s.id.clone());
            Ok(())
        }
        fn stop(&mut self) {
            *self.w.running.lock().unwrap() = None;
        }
        fn foreign(&self) -> Vec<(String, u32)> {
            match self.foreign_after_starts {
                Some(n) if self.starts >= n => vec![("winws2.exe".into(), 4242)],
                _ => vec![],
            }
        }
        fn end_foreign(&self) -> Result<(), EngineError> {
            Ok(())
        }
    }

    /// `open` sites get through with no bypass; under strategy "good" every site does.
    struct FakeProber {
        w: World,
        open: &'static [&'static str],
    }

    impl Prober for FakeProber {
        fn probe(&self, site: &str) -> Outcome {
            let running = self.w.running.lock().unwrap().clone();
            if running.as_deref() == Some("good") || self.open.contains(&site) {
                T
            } else {
                B
            }
        }
    }

    fn strat(id: &str) -> Strategy {
        Strategy {
            id: id.into(),
            name: format!("{id} name"),
            group: "g".into(),
            engine: EngineKind::Winws2,
            args: vec![],
        }
    }

    fn sites(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    struct Setup {
        w: World,
        engine: FakeEngine,
        prober: FakeProber,
    }

    fn setup(open: &'static [&'static str]) -> Setup {
        let w = World::default();
        let engine = FakeEngine {
            w: w.clone(),
            fail: &[],
            foreign_after_starts: None,
            starts: 0,
        };
        let prober = FakeProber { w: w.clone(), open };
        Setup { w, engine, prober }
    }

    fn ranking<'a>(strategies: &'a [Strategy], sites: &'a [String], previous: Option<&'a Strategy>) -> Ranking<'a> {
        Ranking {
            strategies,
            sites,
            previous,
            settle: Duration::ZERO,
            ranked_at: "2026-12-13",
        }
    }

    #[test]
    fn runner_reports_each_result_before_the_next_start_and_restores_previous_else_progress_and_state_are_lost() {
        let mut s = setup(&["google.com"]);
        let list = [strat("bad"), strat("good"), strat("broken")];
        s.engine.fail = &["broken"];
        let prev = strat("prev");
        let site_list = sites(&["x.com", "google.com"]);
        let log = s.w.log.clone();
        let mut results = Vec::new();
        let end = run(
            &ranking(&list, &site_list, Some(&prev)),
            &mut s.engine,
            &s.prober,
            &AtomicBool::new(false),
            &mut |p| match p {
                Progress::Baseline(b) => {
                    assert_eq!(b.len(), 2);
                    log.lock().unwrap().push("baseline".into());
                }
                Progress::Result {
                    done,
                    total,
                    name,
                    result,
                } => {
                    log.lock().unwrap().push(format!("result {done}/{total} {name}"));
                    results.push(result.clone());
                }
            },
        );
        assert_eq!(end, End::Done);
        assert_eq!(
            *s.w.log.lock().unwrap(),
            [
                "baseline",
                "start bad",
                "result 1/3 bad name",
                "start good",
                "result 2/3 good name",
                "start broken",
                "result 3/3 broken name",
                "start prev"
            ]
        );
        assert!(!results[0].pass && results[0].valid);
        assert_eq!((results[1].through, results[1].total), (6, 6));
        assert!(results[1].pass);
        assert!(!results[2].valid);
    }

    #[test]
    fn runner_cancel_stops_between_strategies_and_restores_previous_else_cancel_is_ignored() {
        let mut s = setup(&[]);
        let list = [strat("a"), strat("b"), strat("c")];
        let prev = strat("prev");
        let site_list = sites(&["x.com"]);
        let cancel = AtomicBool::new(false);
        let end = run(
            &ranking(&list, &site_list, Some(&prev)),
            &mut s.engine,
            &s.prober,
            &cancel,
            &mut |p| {
                if let Progress::Result { .. } = p {
                    cancel.store(true, Ordering::Relaxed);
                }
            },
        );
        assert_eq!(end, End::Cancelled);
        assert_eq!(*s.w.log.lock().unwrap(), ["start a", "start prev"]);
    }

    #[test]
    fn runner_foreign_engine_aborts_else_two_engines_run_at_once() {
        let mut s = setup(&[]);
        s.engine.foreign_after_starts = Some(1);
        let list = [strat("a"), strat("b")];
        let prev = strat("prev");
        let site_list = sites(&["x.com"]);
        let end = run(
            &ranking(&list, &site_list, Some(&prev)),
            &mut s.engine,
            &s.prober,
            &AtomicBool::new(false),
            &mut |_| {},
        );
        assert_eq!(end, End::Foreign(vec![("winws2.exe".into(), 4242)]));
        assert_eq!(*s.w.log.lock().unwrap(), ["start a"]);
    }

    #[test]
    fn runner_foreign_at_start_stops_our_engine_else_it_keeps_running_behind_conflict() {
        let mut s = setup(&[]);
        s.engine.foreign_after_starts = Some(0);
        *s.w.running.lock().unwrap() = Some("prev".into());
        let list = [strat("a")];
        let site_list = sites(&["x.com"]);
        let end = run(
            &ranking(&list, &site_list, None),
            &mut s.engine,
            &s.prober,
            &AtomicBool::new(false),
            &mut |_| {},
        );
        assert_eq!(end, End::Foreign(vec![("winws2.exe".into(), 4242)]));
        assert_eq!(*s.w.running.lock().unwrap(), None);
        assert!(s.w.log.lock().unwrap().is_empty());
    }

    #[test]
    fn runner_all_open_baseline_is_no_bypass_needed_and_starts_nothing_else_ranking_runs_for_nothing() {
        let mut s = setup(&["x.com", "google.com"]);
        let list = [strat("a")];
        let site_list = sites(&["x.com", "google.com"]);
        let end = run(
            &ranking(&list, &site_list, None),
            &mut s.engine,
            &s.prober,
            &AtomicBool::new(false),
            &mut |_| {},
        );
        assert_eq!(end, End::NoBypassNeeded);
        assert!(s.w.log.lock().unwrap().is_empty());
    }

    #[test]
    fn runner_empty_sites_is_no_test_sites_else_every_method_passes_on_zero_probes() {
        let mut s = setup(&[]);
        let list = [strat("a")];
        let mut called = false;
        let end = run(
            &ranking(&list, &[], None),
            &mut s.engine,
            &s.prober,
            &AtomicBool::new(false),
            &mut |_| called = true,
        );
        assert_eq!(end, End::NoTestSites);
        assert!(!called && s.w.log.lock().unwrap().is_empty());
    }

    #[test]
    fn health_all_unreachable_is_no_internet_else_an_outage_triggers_fallback() {
        struct Down;
        impl Prober for Down {
            fn probe(&self, _: &str) -> Outcome {
                Outcome::Unreachable
            }
        }
        assert!(health(&Down, &sites(&["x.com", "google.com"])).no_internet);
        let mut e = setup(&[]).engine;
        let list = [strat("a")];
        let site_list = sites(&["x.com"]);
        let end = run(
            &ranking(&list, &site_list, None),
            &mut e,
            &Down,
            &AtomicBool::new(false),
            &mut |_| {},
        );
        assert_eq!(
            end,
            End::NoInternet,
            "offline ranking would overwrite good results with failures"
        );
        assert!(e.w.log.lock().unwrap().is_empty());
        let s = setup(&["google.com"]);
        let h = health(&s.prober, &sites(&["x.com", "google.com"]));
        assert!(!h.no_internet);
        let one = [("x.com".to_string(), B), ("google.com".to_string(), T)];
        assert_eq!(h.outcomes, [one.clone(), one.clone(), one].concat());
    }
}
