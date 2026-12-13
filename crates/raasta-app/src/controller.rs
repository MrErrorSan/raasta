//! The controller: config, state and catalogue; the chain driven from the UI thread; setup, probes, connect and
//! ranking on short-lived worker threads that post back with `invoke_from_event_loop`. It owns the `Winws`, so any
//! exit of Raasta ends the engine (Job Object, D6).

use std::cell::RefMut;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use raasta_core::catalogue::{self, Paths};
use raasta_core::chain::{Chain, Conn};
use raasta_core::config::{self, Config, Mode, DEFAULT_TEST_SITES};
use raasta_core::domains::{check_add, normalize, AddError};
use raasta_core::state::{Baseline, State};
use raasta_core::{rank, Engine, Outcome, RankResult, Strategy};
use raasta_engine::download::{self, SetupError, Step};
use raasta_engine::{autostart, sites, winws::Winws};
use raasta_scan::probe::Curl;
use raasta_scan::runner::{self, End, Progress, Ranking};

use crate::app::{log, with, Action, App};
use crate::platform;
use crate::view::{self, Method, Recheck, TestSite, UiState};

/// The first "min left" estimate, before any method is done.
const SECS_PER_METHOD: u32 = 10;
const APPLYING: &str = "Applying…";
const APPLIED: &str = "Applied";
const DUPLICATE: &str = "Already in your list.";
const INVALID: &str = "That doesn't look like a site.";

pub struct Ctl {
    cfg: Config,
    state: State,
    strategies: Vec<Strategy>,
    chain: Chain,
    /// `None` while a worker starts it (about 1 s) or runs a ranking.
    engine: Option<Winws>,
    /// Bumped by Disconnect and Conflict: a worker stops what it started, and its results are dropped.
    epoch: Arc<AtomicU32>,
    /// The latest job: an older job's results are dropped.
    seq: u32,
    cancel: Arc<AtomicBool>,
    timer: slint::Timer,
    /// While in Conflict: looks again for the foreign engine (A13).
    watch: slint::Timer,
    /// Strategy ids in `Model::methods` order.
    rows: Vec<String>,
    /// The latest time per test site.
    ms: BTreeMap<String, u32>,
    /// Test sites waiting for their first check.
    checking: Vec<String>,
    last_worked: String,
    search: Option<Search>,
    undo_pin: Option<Option<String>>,
    /// Asked for while the engine was out; run when it's back.
    queue: Queue,
    recheck: Recheck,
    applying: bool,
    /// "winws2.exe (PID 1234)" (Conflict details).
    foreign: String,
}

#[derive(Default)]
struct Queue {
    connect: bool,
    find: bool,
    check: Vec<String>,
}

struct Search {
    from_on: bool,
    first: bool,
    started: Instant,
    prev: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Feeds the chain.
    Check,
    /// Baselines only, with the engine off.
    Baseline,
}

struct Job {
    /// Probed with the engine stopped.
    baseline: Vec<String>,
    start: Option<Strategy>,
    probe: Vec<String>,
}

struct Done {
    baseline: Vec<(String, Outcome)>,
    start_failed: bool,
    probes: Vec<(String, Outcome)>,
}

fn post(f: impl FnOnce(&Rc<App>) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || with(f));
}

fn setup_error(e: SetupError) -> UiState {
    match e {
        SetupError::Download => UiState::CouldntDownload,
        SetupError::Antivirus { .. } => UiState::Antivirus,
        SetupError::Damaged => UiState::Damaged,
    }
}

impl Ctl {
    fn save_cfg(&self) {
        if let Err(e) = self.cfg.save(&config::config_path()) {
            log(&format!("config.toml not saved: {e}"));
        }
    }

    fn save_state(&self) {
        if let Err(e) = self.state.save(&config::state_path()) {
            log(&format!("state.toml not saved: {e}"));
        }
    }

    /// A ranking finished or was cancelled at least once.
    fn ranked(&self) -> bool {
        self.state.last_rank.is_some()
    }

    fn strategy(&self, id: &str) -> Option<Strategy> {
        self.strategies.iter().find(|s| s.id == id).cloned()
    }

    fn load_catalogue(&mut self) {
        let dir = config::engine_dir();
        if let Err(e) = download::write_vendored(&dir) {
            log(&format!("blobs not written: {e}"));
        }
        let (s, rejected) = catalogue::load(catalogue::STRATEGIES_TOML, &Paths::under(&dir), &|p| p.exists());
        for r in rejected {
            log(&format!("method {} rejected: {}", r.id, r.reason));
        }
        self.strategies = s;
        self.refresh_ranking();
    }

    /// Sorts the results and hands the chain the rank order, unranked catalogue entries after them.
    fn refresh_ranking(&mut self) {
        let ids: Vec<String> = self.strategies.iter().map(|s| s.id.clone()).collect();
        rank::sort(&mut self.state.result, &ids);
        let mut ranked: Vec<(String, bool)> = (self.state.result.iter())
            .filter(|r| r.valid && ids.contains(&r.id))
            .map(|r| (r.id.clone(), r.pass))
            .collect();
        for id in ids {
            if !self.state.result.iter().any(|r| r.id == id) {
                ranked.push((id, false));
            }
        }
        self.chain.set_ranking(ranked);
    }

    fn sync_chain(&mut self) {
        self.chain.tests = self.cfg.test_sites.clone();
        self.chain.pinned = self.cfg.pinned.clone();
        self.chain.fallback = self.cfg.fallback;
    }

    /// Every test site, plus the list in "Only these sites".
    fn connect_sites(&self) -> Vec<String> {
        let mut v = self.cfg.test_sites.clone();
        if self.cfg.mode == Mode::Only {
            v.extend(self.cfg.sites_only.iter().cloned());
        }
        v
    }

    /// Health round (A6): the blocked test sites, plus the list in "Only these sites".
    fn health_sites(&self) -> Vec<String> {
        let mut v: Vec<String> = (self.cfg.test_sites.iter())
            .filter(|t| self.state.baseline.get(*t) != Some(&Baseline::Open))
            .cloned()
            .collect();
        if self.cfg.mode == Mode::Only {
            v.extend(self.cfg.sites_only.iter().cloned());
        }
        v
    }

    fn write_filter(&mut self) {
        let lists = Paths::under(&config::engine_dir()).lists;
        let filter = sites::write(&lists, &self.cfg, &self.state.baseline).unwrap_or_else(|e| {
            log(&format!("site list not written: {e}"));
            None
        });
        if let Some(e) = self.engine.as_mut() {
            e.filter = filter;
        }
    }

    fn record_baseline(&mut self, outcomes: &[(String, Outcome)]) {
        if outcomes.iter().all(|(_, o)| *o == Outcome::Unreachable) {
            return;
        }
        for (site, o) in outcomes {
            let b = if o.is_through() {
                Baseline::Open
            } else {
                Baseline::Blocked
            };
            self.state.baseline.insert(site.clone(), b);
        }
        self.record_ms(outcomes);
        self.save_state();
    }

    fn record_ms(&mut self, outcomes: &[(String, Outcome)]) {
        for (site, o) in outcomes {
            if let Outcome::Through { tls_ms, .. } = o {
                self.ms.insert(site.clone(), *tls_ms);
            }
            self.checking.retain(|c| c != site);
        }
    }
}

impl App {
    fn ctl(&self) -> RefMut<'_, Ctl> {
        RefMut::map(self.ctl.borrow_mut(), |c| c.as_mut().expect("controller"))
    }

    /// A20 Apply: the controller's config is the one that's saved, so later saves keep the new size.
    pub fn save_ui_scale(&self, k: f32) -> bool {
        let mut c = self.ctl.borrow_mut();
        let Some(c) = c.as_mut() else { return false };
        c.cfg.ui_scale = k;
        c.save_cfg();
        true
    }

    /// The real path (not `--ui-state`): load everything and show where Raasta stands.
    pub fn start_controller(self: &Rc<Self>, tray: bool) {
        let dir = config::engine_dir();
        let state = State::load(&config::state_path());
        let installed = dir.join("bin").join("winws2.exe").exists();
        let verified = if installed {
            download::verify_installed(&dir)
        } else {
            Err(SetupError::Download)
        };
        let ranked = state.as_ref().is_some_and(|s| s.last_rank.is_some());
        let ui = match (ranked, verified) {
            (true, Ok(())) => UiState::Off,
            (true, Err(e)) if installed => setup_error(e),
            _ => UiState::SetupDriver,
        };
        let engine = Winws::new(dir).map_err(|e| log(&format!("engine: {e}"))).ok();
        let mut c = Ctl {
            cfg: Config::load(&config::config_path()),
            state: state.unwrap_or_default(),
            strategies: Vec::new(),
            chain: Chain::default(),
            engine,
            epoch: Arc::new(AtomicU32::new(0)),
            seq: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            timer: slint::Timer::default(),
            watch: slint::Timer::default(),
            rows: Vec::new(),
            ms: BTreeMap::new(),
            checking: Vec::new(),
            last_worked: String::new(),
            search: None,
            undo_pin: None,
            queue: Queue::default(),
            recheck: Recheck::No,
            applying: false,
            foreign: String::new(),
        };
        c.sync_chain();
        if ui == UiState::Off {
            c.load_catalogue();
        }
        let reconnect = tray && c.cfg.was_connected && ui == UiState::Off;
        *self.ctl.borrow_mut() = Some(c);
        self.show(Some(ui));
        if reconnect {
            self.connect(None);
        }
    }

    pub fn act(self: &Rc<Self>, action: Action) {
        match action {
            Action::Connect => self.connect(None),
            Action::Disconnect | Action::CancelConnect => self.disconnect(),
            Action::StartSetup => self.setup(),
            Action::NotNow => self.show(Some(UiState::NotSetUp)),
            Action::SetUp => self.show(Some(UiState::SetupDriver)),
            Action::Recheck => {
                self.ctl().recheck = Recheck::Checking;
                let probe = self.ctl().connect_sites();
                self.show(Some(self.conn_ui()));
                self.spawn(
                    Kind::Check,
                    Job {
                        baseline: Vec::new(),
                        start: None,
                        probe,
                    },
                );
            }
            Action::FindBest => self.find_best(false),
            Action::TryNext => {
                let next = {
                    let mut c = self.ctl();
                    if c.cfg.pinned.take().is_some() {
                        c.save_cfg();
                        c.sync_chain();
                    }
                    c.chain.try_next()
                };
                self.after_chain(Conn::Trouble { all_failing: false }, next);
            }
            Action::CancelSearch => self.ctl().cancel.store(true, Ordering::Relaxed),
            Action::StopForeign => {
                let r = self.ctl().engine.as_ref().map(|e| e.end_foreign());
                match r {
                    Some(Ok(())) => self.connect(None),
                    Some(Err(e)) => {
                        log(&format!("Stop it for me: {e}"));
                        if !self.foreign_found() {
                            self.show(Some(UiState::Conflict));
                        }
                    }
                    None => {}
                }
            }
            Action::PickMethod(i) => {
                {
                    let mut c = self.ctl();
                    let Some(id) = c.rows.get(i).cloned() else { return };
                    c.undo_pin = Some(c.cfg.pinned.replace(id));
                    c.save_cfg();
                    c.sync_chain();
                }
                self.sync();
                {
                    let mut m = self.model.borrow_mut();
                    m.pick_note = (m.pinned.and_then(|p| m.methods.get(p)))
                        .is_some_and(|x| m.tests.iter().any(|t| x.fails.contains(&t.domain)));
                }
                self.reconnect_or_show();
            }
            Action::Unpin => {
                {
                    let mut c = self.ctl();
                    c.cfg.pinned = None;
                    c.undo_pin = None;
                    c.save_cfg();
                    c.sync_chain();
                }
                self.model.borrow_mut().pick_note = false;
                self.show(None);
            }
            Action::Keep => {
                self.model.borrow_mut().pick_note = false;
                self.render();
            }
            Action::Undo => {
                {
                    let mut c = self.ctl();
                    let Some(prev) = c.undo_pin.take() else { return };
                    c.cfg.pinned = prev;
                    c.save_cfg();
                    c.sync_chain();
                }
                self.model.borrow_mut().pick_note = false;
                self.reconnect_or_show();
            }
            Action::AddTestSite(input) => {
                let r = check_add(&input, &self.ctl().cfg.test_sites, None);
                let note = match r {
                    Ok(d) => {
                        self.ctl().cfg.test_sites.push(d.clone());
                        self.model.borrow_mut().add_note.clear();
                        self.close_add_input();
                        self.check_new(vec![d]);
                        return;
                    }
                    Err(AddError::Duplicate) => DUPLICATE,
                    Err(_) => INVALID,
                };
                self.model.borrow_mut().add_note = note.into();
                self.render();
            }
            Action::RemoveTestSite(d) => {
                {
                    let mut c = self.ctl();
                    c.cfg.test_sites.retain(|t| *t != d);
                    c.state.baseline.remove(&d);
                    c.ms.remove(&d);
                    c.save_cfg();
                    c.save_state();
                    c.sync_chain();
                }
                self.reconnect_or_show();
            }
            Action::RestoreTestSites => {
                let sites: Vec<String> = DEFAULT_TEST_SITES.iter().map(|s| s.to_string()).collect();
                self.ctl().cfg.test_sites = sites.clone();
                self.check_new(sites);
            }
            Action::SetFallback(on) => {
                let mut c = self.ctl();
                c.cfg.fallback = on;
                c.save_cfg();
                c.sync_chain();
                drop(c);
                self.show(None);
            }
            Action::SetMode(mode) => {
                {
                    let mut c = self.ctl();
                    c.cfg.mode = mode;
                    c.save_cfg();
                }
                self.note(None, APPLYING);
                self.apply();
            }
            Action::AddSite(input) => {
                let r = {
                    let mut c = self.ctl();
                    let c = &mut *c;
                    let except = c.cfg.mode == Mode::AllExcept;
                    let list = if except {
                        &mut c.cfg.sites_except
                    } else {
                        &mut c.cfg.sites_only
                    };
                    let r = check_add(&input, list, except.then_some(&c.cfg.test_sites[..]));
                    if let Ok(d) = &r {
                        list.push(d.clone());
                        c.save_cfg();
                    }
                    r
                };
                match r {
                    Ok(d) => {
                        self.clear_site_entry();
                        self.note(Some(d), APPLYING);
                        self.apply();
                    }
                    Err(AddError::Duplicate) => {
                        self.note(normalize(&input), DUPLICATE);
                        self.render();
                    }
                    Err(e) => {
                        let mut m = self.model.borrow_mut();
                        m.site_notes.clear();
                        m.sites_note = match e {
                            AddError::IsTestSite => "This is one of your test sites. Remove it there first.",
                            _ => INVALID,
                        }
                        .into();
                        m.sites_note_error = true;
                        drop(m);
                        self.render();
                    }
                }
            }
            Action::RemoveSite(d) => {
                {
                    let mut c = self.ctl();
                    let c = &mut *c;
                    let list = match c.cfg.mode {
                        Mode::AllExcept => &mut c.cfg.sites_except,
                        Mode::Only => &mut c.cfg.sites_only,
                    };
                    list.retain(|s| *s != d);
                    c.save_cfg();
                }
                self.note(None, APPLYING);
                self.apply();
            }
            Action::SetStartWithWindows(on) => {
                let r = if on {
                    std::env::current_exe().and_then(|exe| autostart::enable(&exe))
                } else {
                    autostart::disable()
                };
                match r {
                    Ok(()) => {
                        let mut c = self.ctl();
                        c.cfg.start_with_windows = on;
                        c.save_cfg();
                    }
                    Err(e) => log(&format!("Start with Windows: {e}")),
                }
                self.show(None);
            }
            Action::SetCheckMinutes(n) => {
                {
                    let mut c = self.ctl();
                    c.cfg.check_minutes = n;
                    c.save_cfg();
                }
                self.arm_timer();
                self.show(None);
            }
            Action::OpenConfigFolder => {
                let _ = std::process::Command::new("explorer.exe")
                    .arg(config::data_dir())
                    .spawn();
            }
            Action::Quit => {
                if let Some(e) = self.ctl().engine.as_mut() {
                    e.stop();
                }
                raasta_engine::unload_driver(&config::engine_dir());
                let _ = slint::quit_event_loop();
            }
        }
    }

    // ---------------------------------------------------------------------------------------------------------------
    // The model

    fn show(&self, state: Option<UiState>) {
        self.sync();
        if let Some(s) = state {
            self.model.borrow_mut().state = s;
        }
        self.render();
    }

    /// Copies config, state and chain into the model. Choose ▾ rows are grouped the way the view groups them, so a
    /// row's index is its index in `rows`.
    fn sync(&self) {
        let mut c = self.ctl();
        let tests = c.cfg.test_sites.clone();
        let mut rows: Vec<(String, Method)> = (c.chain.order().into_iter())
            .map(|id| {
                let r = c.state.result.iter().find(|r| r.id == id);
                let mut fails = r.map_or_else(|| tests.clone(), |r| r.failed_sites.clone());
                if let Some((_, f)) = c.chain.demoted.iter().find(|(d, _)| d == id) {
                    fails.extend(f.iter().cloned());
                }
                fails.retain(|f| tests.contains(f));
                let name = c.strategies.iter().find(|s| s.id == id).map_or(id, |s| s.name.as_str());
                let ms = r.filter(|r| r.through > 0).map(|r| r.median_tls_ms);
                let m = Method {
                    name: name.to_string(),
                    ms,
                    fails,
                };
                (id.to_string(), m)
            })
            .collect();
        rows.sort_by_key(|(_, m)| !(m.fails.is_empty() && !tests.is_empty()));
        let pos = |id: Option<&str>| id.and_then(|id| rows.iter().position(|(r, _)| r == id));
        let using = match c.chain.state {
            Conn::Off => c.chain.order().first().map(|s| s.to_string()),
            _ => c.chain.current.clone(),
        };
        let mut m = self.model.borrow_mut();
        m.tests = (tests.iter())
            .map(|d| TestSite {
                domain: d.clone(),
                blocked: c.state.baseline.get(d) != Some(&Baseline::Open),
                ms: c.ms.get(d).copied(),
                checking: c.checking.contains(d),
            })
            .collect();
        m.in_use = pos(using.as_deref()).unwrap_or(0);
        m.pinned = pos(c.cfg.pinned.as_deref());
        m.failing = c.chain.failing.clone();
        m.fallback = c.cfg.fallback;
        m.mode = c.cfg.mode;
        m.sites_except = c.cfg.sites_except.clone();
        m.sites_only = c.cfg.sites_only.clone();
        m.start_with_windows = c.cfg.start_with_windows;
        m.check_minutes = c.cfg.check_minutes;
        m.foreign = c.foreign.clone();
        let (ids, methods): (Vec<String>, Vec<Method>) = rows.into_iter().unzip();
        m.methods = methods;
        c.rows = ids;
    }

    fn conn_ui(&self) -> UiState {
        let c = self.ctl();
        match c.chain.state {
            Conn::Off => UiState::Off,
            Conn::Connecting => UiState::Connecting,
            Conn::FallingBack => UiState::FallingBack,
            Conn::Connected => UiState::Connected,
            Conn::SomeFail => UiState::SomeFail { recheck: c.recheck },
            Conn::Switched => UiState::Switched,
            Conn::Trouble { all_failing: true } => UiState::Trouble,
            Conn::Trouble { all_failing: false } => UiState::TroubleSwitchingOff,
            Conn::NoInternet => UiState::NoInternet {
                last_worked: c.last_worked.clone(),
            },
            Conn::Unchecked => UiState::NoTestSites,
        }
    }

    /// A site-list note: on the row for an added domain, else under the input.
    fn note(&self, domain: Option<String>, text: &str) {
        let mut m = self.model.borrow_mut();
        m.sites_note_error = false;
        match domain {
            Some(d) => {
                m.sites_note.clear();
                m.site_notes = vec![(d, text.into())];
            }
            None => {
                m.site_notes.clear();
                m.sites_note = text.into();
            }
        }
    }

    fn applied(&self) {
        let mut m = self.model.borrow_mut();
        for (_, n) in m.site_notes.iter_mut().filter(|(_, n)| n == APPLYING) {
            *n = APPLIED.into();
        }
        if m.sites_note == APPLYING {
            m.sites_note = APPLIED.into();
        }
    }

    // ---------------------------------------------------------------------------------------------------------------
    // Connect, checks, fallback

    fn connect(self: &Rc<Self>, prefer: Option<String>) {
        let id = {
            let mut c = self.ctl();
            if c.strategies.is_empty() {
                // The engine is set up but no method can be used: download it again.
                drop(c);
                self.show(Some(UiState::Damaged));
                return;
            }
            if c.engine.is_none() {
                c.queue.connect = true;
                return;
            }
            let Some(id) = c.chain.connect(prefer.as_deref()) else {
                return;
            };
            c.recheck = Recheck::No;
            if !c.cfg.was_connected {
                c.cfg.was_connected = true;
                c.save_cfg();
            }
            id
        };
        self.show(Some(UiState::Connecting));
        self.start(id);
    }

    /// While connected, restart with the same method and check again (site changes, pin); else just show.
    fn reconnect_or_show(self: &Rc<Self>) {
        let current = {
            let c = self.ctl();
            (c.chain.state != Conn::Off).then(|| c.chain.current.clone())
        };
        match current {
            Some(id) => self.connect(id),
            None => self.show(None),
        }
    }

    fn apply(self: &Rc<Self>) {
        if self.ctl().chain.state == Conn::Off {
            self.applied();
            self.show(None);
        } else {
            self.ctl().applying = true;
            self.reconnect_or_show();
        }
    }

    /// Starts `id` with the site filter written, then checks the sites once.
    fn start(self: &Rc<Self>, id: String) {
        if self.foreign_found() {
            return;
        }
        let job = {
            let mut c = self.ctl();
            c.write_filter();
            c.strategy(&id).map(|s| Job {
                baseline: Vec::new(),
                start: Some(s),
                probe: c.connect_sites(),
            })
        };
        match job {
            Some(job) => self.spawn(Kind::Check, job),
            None => {
                let next = self.ctl().chain.start_failed();
                self.after_chain(Conn::Connecting, next);
            }
        }
    }

    /// Runs a job on a worker. The engine goes out only to stop it for baselines and to start a method, and comes
    /// back before the probes, so Disconnect can stop it at once.
    fn spawn(self: &Rc<Self>, kind: Kind, job: Job) {
        let needs_engine = job.start.is_some() || !job.baseline.is_empty();
        let (seq, epoch, mine, engine) = {
            let mut c = self.ctl();
            if needs_engine && c.engine.is_none() {
                return;
            }
            c.seq += 1;
            let engine = if needs_engine { c.engine.take() } else { None };
            (c.seq, c.epoch.clone(), c.epoch.load(Ordering::Relaxed), engine)
        };
        std::thread::spawn(move || {
            let current = || epoch.load(Ordering::Relaxed) == mine;
            let (mut baseline, mut start_failed) = (Vec::new(), false);
            if let Some(mut engine) = engine {
                if !job.baseline.is_empty() {
                    engine.stop();
                    baseline = runner::health(&Curl, &job.baseline).outcomes;
                }
                if let Some(s) = job.start.as_ref().filter(|_| current()) {
                    start_failed = (engine.start(s))
                        .map_err(|e| log(&format!("method {}: {e}", s.id)))
                        .is_err();
                }
                if !current() {
                    engine.stop();
                }
                post(move |a| a.engine_back(engine));
            }
            let probes = if start_failed || !current() {
                Vec::new()
            } else {
                runner::health(&Curl, &job.probe).outcomes
            };
            let done = Done {
                baseline,
                start_failed,
                probes,
            };
            post(move |a| a.job_done(seq, mine, kind, done));
        });
    }

    /// The engine is back from a worker: run what was asked for meanwhile.
    fn engine_back(self: &Rc<Self>, engine: Winws) {
        let q = {
            let mut c = self.ctl();
            c.engine = Some(engine);
            std::mem::take(&mut c.queue)
        };
        if q.find {
            self.find_best(false);
        } else if !q.check.is_empty() {
            self.check_new(q.check);
        } else if q.connect {
            let current = {
                let c = self.ctl();
                c.chain.current.clone().filter(|_| c.chain.state != Conn::Off)
            };
            self.connect(current);
        }
    }

    fn job_done(self: &Rc<Self>, seq: u32, epoch: u32, kind: Kind, d: Done) {
        let (was, next) = {
            let mut c = self.ctl();
            c.record_baseline(&d.baseline);
            c.record_ms(&d.probes);
            if seq != c.seq || epoch != c.epoch.load(Ordering::Relaxed) || kind == Kind::Baseline {
                drop(c);
                self.show(None);
                return;
            }
            let was = c.chain.state;
            let next = if d.start_failed {
                c.chain.start_failed()
            } else {
                c.chain.check(&d.probes)
            };
            (was, next)
        };
        self.after_chain(was, next);
    }

    /// A `winws`/`winws2` Raasta didn't start is running: stop ours, show Conflict, and watch for it to end (A13).
    fn foreign_found(self: &Rc<Self>) -> bool {
        let list = self.ctl().engine.as_ref().map(|e| e.foreign()).unwrap_or_default();
        self.enter_conflict(list)
    }

    fn enter_conflict(self: &Rc<Self>, list: Vec<(String, u32)>) -> bool {
        let Some((name, pid)) = list.into_iter().next() else {
            return false;
        };
        {
            let mut c = self.ctl();
            c.foreign = format!("{name} (PID {pid})");
            c.epoch.fetch_add(1, Ordering::Relaxed);
            c.chain.disconnect();
            c.timer.stop();
            if let Some(e) = c.engine.as_mut() {
                e.stop();
            }
            c.watch.start(slint::TimerMode::Repeated, Duration::from_secs(3), || {
                with(|a| a.conflict_tick())
            });
        }
        self.show(Some(UiState::Conflict));
        true
    }

    /// Conflict ends when the foreign engine is gone (stopped by hand, too): back on if Raasta was on.
    fn conflict_tick(self: &Rc<Self>) {
        if self.model.borrow().state != UiState::Conflict {
            self.ctl().watch.stop();
            return;
        }
        let (gone, on, ranked) = {
            let c = self.ctl();
            let gone = c.engine.as_ref().is_some_and(|e| e.foreign().is_empty());
            (gone, c.cfg.was_connected, c.ranked())
        };
        if !gone {
            return;
        }
        self.ctl().watch.stop();
        match (on, ranked) {
            (true, true) => self.connect(None),
            (_, true) => self.show(Some(UiState::Off)),
            _ => self.show(Some(UiState::SetupDriver)),
        }
    }

    /// After a chain event: start the next method of the walk, or show where it landed.
    fn after_chain(self: &Rc<Self>, was: Conn, next: Option<String>) {
        if let Some(id) = next {
            self.show(Some(UiState::FallingBack));
            self.start(id);
            return;
        }
        let switched = {
            let mut c = self.ctl();
            let st = c.chain.state;
            if matches!(st, Conn::Connected | Conn::Switched) {
                c.last_worked = platform::now().1;
            }
            if c.recheck == Recheck::Checking {
                c.recheck = if st == Conn::SomeFail {
                    Recheck::Done
                } else {
                    Recheck::No
                };
            }
            if std::mem::take(&mut c.applying) {
                self.applied();
            }
            let id = c.chain.current.clone().unwrap_or_default();
            (st == Conn::Switched && was == Conn::FallingBack).then(|| c.strategy(&id).map_or(id, |s| s.name))
        };
        self.arm_timer();
        self.show(Some(self.conn_ui()));
        if let Some(name) = switched {
            platform::notify(&name, &view::front(&self.model.borrow()).line);
        }
    }

    /// Health checks every `check_minutes`, only while connected with test sites (A6, A7).
    fn arm_timer(&self) {
        let c = self.ctl();
        let on = !c.cfg.test_sites.is_empty()
            && matches!(
                c.chain.state,
                Conn::Connected | Conn::SomeFail | Conn::Switched | Conn::Trouble { .. } | Conn::NoInternet
            );
        if on {
            let every = Duration::from_secs(60 * c.cfg.check_minutes as u64);
            c.timer
                .start(slint::TimerMode::Repeated, every, || with(|a| a.health()));
        } else {
            c.timer.stop();
        }
    }

    fn health(self: &Rc<Self>) {
        let probe = { self.ctl().health_sites() };
        if !probe.is_empty() {
            self.spawn(
                Kind::Check,
                Job {
                    baseline: Vec::new(),
                    start: None,
                    probe,
                },
            );
        }
    }

    fn disconnect(self: &Rc<Self>) {
        {
            let mut c = self.ctl();
            c.epoch.fetch_add(1, Ordering::Relaxed);
            c.queue = Queue::default();
            c.chain.disconnect();
            c.timer.stop();
            c.recheck = Recheck::No;
            if let Some(e) = c.engine.as_mut() {
                e.stop();
            }
            c.cfg.was_connected = false;
            c.save_cfg();
        }
        self.show(Some(UiState::Off));
    }

    /// New test sites: "Checking…", then their result without Raasta. While connected the engine stops for that
    /// probe, then restarts with the same method and checks again. While the engine is out, this waits for it.
    fn check_new(self: &Rc<Self>, sites: Vec<String>) {
        let current = {
            let mut c = self.ctl();
            c.save_cfg();
            c.sync_chain();
            for s in &sites {
                // Until its baseline is in, it counts as blocked, so "Only these sites" covers it.
                c.state.baseline.entry(s.clone()).or_insert(Baseline::Blocked);
                if !c.checking.contains(s) {
                    c.checking.push(s.clone());
                }
            }
            if c.engine.is_none() {
                c.queue.check.extend(sites);
                drop(c);
                self.show(None);
                return;
            }
            (c.chain.state != Conn::Off).then(|| c.chain.current.clone())
        };
        if current.is_some() && self.foreign_found() {
            return;
        }
        let job = {
            let mut c = self.ctl();
            let start = match current.map(|id| c.chain.connect(id.as_deref())) {
                Some(Some(id)) => {
                    c.write_filter();
                    c.strategy(&id)
                }
                _ => None,
            };
            let probe = if start.is_some() { c.connect_sites() } else { Vec::new() };
            Job {
                baseline: sites,
                start,
                probe,
            }
        };
        let live = job.start.is_some();
        self.show(live.then_some(UiState::Connecting));
        self.spawn(if live { Kind::Check } else { Kind::Baseline }, job);
    }

    // ---------------------------------------------------------------------------------------------------------------
    // Setup and ranking

    fn setup(self: &Rc<Self>) {
        let dir = config::engine_dir();
        // Damaged (also: no usable method) downloads again even when the files check out.
        let force = self.model.borrow().state == UiState::Damaged;
        std::thread::spawn(move || {
            let verified = if force {
                Err(SetupError::Damaged)
            } else {
                download::verify_installed(&dir)
            };
            let r = verified.or_else(|_| {
                download::install(&dir, &mut |step| {
                    let s = match step {
                        Step::Downloading { done, total } => UiState::SetupDownload {
                            done_mb: done as f32 / 1_048_576.0,
                            total_mb: total as f32 / 1_048_576.0,
                        },
                        Step::Checking => UiState::SetupVerify,
                    };
                    post(move |a| a.show(Some(s)));
                })
            });
            post(move |a| match r {
                Ok(()) => {
                    a.ctl().load_catalogue();
                    if a.ctl().strategies.is_empty() {
                        a.show(Some(UiState::Damaged));
                    } else {
                        a.find_best(true);
                    }
                }
                Err(e) => a.show(Some(setup_error(e))),
            });
        });
    }

    /// Find the best method (A7), or the first-start ranking. Protection is off while it runs.
    fn find_best(self: &Rc<Self>, first: bool) {
        let from_on = !first && self.model.borrow().state.live();
        let (state, job) = {
            let mut c = self.ctl();
            let Some(mut engine) = c.engine.take() else {
                c.queue.find = true;
                return;
            };
            c.epoch.fetch_add(1, Ordering::Relaxed);
            let prev = c.chain.current.clone().filter(|_| from_on);
            c.chain.disconnect();
            c.timer.stop();
            // No site filter: every test site gets the trick, in either mode.
            engine.filter = None;
            c.cancel.store(false, Ordering::Relaxed);
            c.search = Some(Search {
                from_on,
                first,
                started: Instant::now(),
                prev,
            });
            let total = c.strategies.len() as u32;
            let state = if first {
                UiState::SetupRank { tested: 0, total }
            } else {
                UiState::Searching {
                    tested: 0,
                    total,
                    minutes_left: (total * SECS_PER_METHOD).div_ceil(60),
                    from_on,
                }
            };
            let job = (engine, c.strategies.clone(), c.cfg.test_sites.clone(), c.cancel.clone());
            (state, job)
        };
        self.show(Some(state));
        let (mut engine, strategies, sites, cancel) = job;
        std::thread::spawn(move || {
            let today = platform::now().0;
            let ranking = Ranking {
                strategies: &strategies,
                sites: &sites,
                previous: None,
                settle: Duration::from_secs(2),
                ranked_at: &today,
            };
            let end = runner::run(&ranking, &mut engine, &Curl, &cancel, &mut |p| match p {
                Progress::Baseline(b) => {
                    let b = b.to_vec();
                    post(move |a| {
                        a.ctl().record_baseline(&b);
                        a.show(None);
                    });
                }
                Progress::Result {
                    done, total, result, ..
                } => {
                    let r = result.clone();
                    post(move |a| a.rank_result(done as u32, total as u32, r));
                }
            });
            post(move |a| a.rank_end(end, engine, today));
        });
    }

    fn rank_result(self: &Rc<Self>, tested: u32, total: u32, r: RankResult) {
        let state = {
            let mut c = self.ctl();
            c.state.put(r);
            c.save_state();
            let Some(s) = c.search.as_ref() else { return };
            let per = s.started.elapsed().as_secs() as u32 / tested.max(1);
            if s.first {
                UiState::SetupRank { tested, total }
            } else {
                UiState::Searching {
                    tested,
                    total,
                    minutes_left: (per * (total - tested)).div_ceil(60),
                    from_on: s.from_on,
                }
            }
        };
        self.show(Some(state));
    }

    /// Back to the state it was in (Off stays Off); the first-start ranking ends Connected.
    fn rank_end(self: &Rc<Self>, end: End, engine: Winws, today: String) {
        let (s, ranked) = {
            let mut c = self.ctl();
            c.engine = Some(engine);
            let s = c.search.take().expect("a search");
            // NoBypassNeeded is a finished check too: else the driver notice returns at every launch.
            if matches!(end, End::Done | End::Cancelled | End::NoBypassNeeded) {
                c.state.last_rank = Some(today);
                c.refresh_ranking();
            }
            c.save_state();
            let ranked = c.ranked();
            (s, ranked)
        };
        match end {
            End::NoBypassNeeded => self.show(Some(UiState::NoBypassNeeded)),
            End::Foreign(list) => {
                self.enter_conflict(list);
            }
            _ if !(s.from_on || s.first) => self.show(Some(UiState::Off)),
            End::Done if ranked => self.connect(None),
            _ if ranked => self.connect(s.prev),
            // The first-start ranking never ran (no internet, no test sites): Continue tries again.
            _ if s.first => self.show(Some(UiState::SetupDriver)),
            _ => self.show(Some(UiState::Off)),
        }
        let check = std::mem::take(&mut self.ctl().queue.check);
        if !check.is_empty() {
            self.check_new(check);
        }
    }
}
