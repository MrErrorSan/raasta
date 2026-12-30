//! The view layer: a [`Model`] (the UI state plus the data Preferences shows) turned into the Slint properties of
//! both windows and the tray. Every string here is UI-SPEC's, word for word. The controller owns a `Model`, changes
//! it, and calls `App::render`.

use raasta_core::config::{Mode, CHECK_MINUTES, REMIND_DAYS, UI_SCALES};
use raasta_core::domains::short_name;
use raasta_core::Verdict;
use slint::{ModelRc, SharedString, VecModel};

use crate::tray::Badge;
use crate::{
    updates, Choice, Dialog, Front, Kind, Look, MethodRow, Panel, PrefsData, PrefsWindow, SiteRow, Tile, Using,
};

/// One row of UI-SPEC's state table, plus the first-start steps.
#[derive(Clone, Debug, PartialEq)]
pub enum UiState {
    SetupDriver,
    SetupDownload {
        done_mb: f32,
        total_mb: f32,
    },
    SetupVerify,
    /// The quick start: methods tried so far, out of the catalogue (QS1).
    SetupQuick {
        tried: u32,
        total: u32,
    },
    Off,
    Connecting,
    FallingBack,
    /// Connected, every test site opens (a switch looks the same: the tray notification names the method).
    Connected,
    /// Connected, some test sites don't open (also with switching off, D-f).
    SomeFail,
    /// Every method that worked has failed: looks like SomeFail, and the search is always due.
    Trouble,
    NoInternet,
    Searching {
        tested: u32,
        total: u32,
        minutes_left: u32,
        from_on: bool,
    },
    Conflict,
    CouldntDownload,
    Antivirus,
    Damaged,
    NoBypassNeeded,
    NoTestSites,
    NotSetUp,
    /// "None" is pinned: on, and nothing runs (D-h).
    NoMethod,
}

impl UiState {
    /// The `--ui-state` names, one per state.
    pub const NAMES: [&'static str; 21] = [
        "setup-driver",
        "setup-download",
        "setup-verify",
        "setup-quick",
        "off",
        "connecting",
        "falling-back",
        "connected",
        "some-fail",
        "trouble",
        "no-internet",
        "searching",
        "searching-off",
        "conflict",
        "err-download",
        "err-antivirus",
        "err-damaged",
        "no-bypass",
        "no-test-sites",
        "not-set-up",
        "no-method",
    ];

    /// The state named on the command line, with the mock's sample numbers.
    pub fn from_name(name: &str) -> Option<UiState> {
        Some(match name {
            "setup-driver" => UiState::SetupDriver,
            "setup-download" => UiState::SetupDownload {
                done_mb: 3.1,
                total_mb: 9.9,
            },
            "setup-verify" => UiState::SetupVerify,
            "setup-quick" => UiState::SetupQuick { tried: 3, total: 33 },
            "off" => UiState::Off,
            "connecting" => UiState::Connecting,
            "falling-back" => UiState::FallingBack,
            "connected" => UiState::Connected,
            "some-fail" => UiState::SomeFail,
            "trouble" => UiState::Trouble,
            "no-internet" => UiState::NoInternet,
            "searching" => UiState::Searching {
                tested: 17,
                total: 33,
                minutes_left: 4,
                from_on: true,
            },
            "searching-off" => UiState::Searching {
                tested: 17,
                total: 33,
                minutes_left: 4,
                from_on: false,
            },
            "conflict" => UiState::Conflict,
            "err-download" => UiState::CouldntDownload,
            "err-antivirus" => UiState::Antivirus,
            "err-damaged" => UiState::Damaged,
            "no-bypass" => UiState::NoBypassNeeded,
            "no-test-sites" => UiState::NoTestSites,
            "not-set-up" => UiState::NotSetUp,
            "no-method" => UiState::NoMethod,
            _ => return None,
        })
    }

    /// Raasta is on (Disconnect is the action).
    pub fn live(&self) -> bool {
        matches!(
            self,
            UiState::Connecting
                | UiState::FallingBack
                | UiState::Connected
                | UiState::SomeFail
                | UiState::Trouble
                | UiState::NoInternet
                | UiState::NoTestSites
                | UiState::NoMethod
        )
    }

    pub fn setup_pending(&self) -> bool {
        matches!(
            self,
            UiState::SetupDriver
                | UiState::SetupDownload { .. }
                | UiState::SetupVerify
                | UiState::SetupQuick { .. }
                | UiState::CouldntDownload
                | UiState::Antivirus
                | UiState::Damaged
                | UiState::NotSetUp
        )
    }

    fn searching(&self) -> bool {
        matches!(self, UiState::Searching { .. })
    }

    /// A walk or a check is starting a method: Check now waits (D-i).
    fn connecting(&self) -> bool {
        matches!(
            self,
            UiState::Connecting | UiState::FallingBack | UiState::SetupQuick { .. }
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TestSite {
    pub domain: String,
    /// Baseline: doesn't open without Raasta.
    pub blocked: bool,
    /// What the last check that applies now found (with Raasta when it's on, else without).
    pub seen: Option<Verdict>,
    /// Right after Add, or during Check now: "Checking…".
    pub checking: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Method {
    /// The UI name ("PTCL fake (md5)").
    pub name: String,
    pub ms: Option<u32>,
    /// Test sites it didn't open in the last search or check.
    pub fails: Vec<String>,
    /// A search or a check has tried it (else it's listed with no result).
    pub tested: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub state: UiState,
    pub tests: Vec<TestSite>,
    /// Rank order (catalogue order before the first full ranking).
    pub methods: Vec<Method>,
    pub in_use: usize,
    pub pinned: Option<usize>,
    /// "None" is pinned (D-h).
    pub none_pinned: bool,
    /// A failing method was just picked: the Keep / Undo note shows.
    pub pick_note: bool,
    /// Test sites the current method doesn't open now.
    pub failing: Vec<String>,
    pub fallback: bool,
    pub mode: Mode,
    pub sites_except: Vec<String>,
    pub sites_only: Vec<String>,
    /// Per-row notes in the site list: (domain, "Applying…" / "Applied" / a duplicate's note).
    pub site_notes: Vec<(String, String)>,
    /// Under the site list's input (a refused add).
    pub sites_note: String,
    /// Under the site list's input: a refusal (red) rather than "Applying…" / "Applied".
    pub sites_note_error: bool,
    /// Under the add-tile input.
    pub add_note: String,
    /// The foreign engine's process name (Conflict's steps).
    pub foreign: String,
    pub start_with_windows: bool,
    pub check_minutes: u32,
    pub remind_days: Option<u32>,
    /// A search is due by the reminder setting (QS6); the view adds Trouble and where a search can start.
    pub find_due: bool,
    pub system_accent: bool,
    pub ui_scale: f32,
    pub scale_pending: Option<f32>,
    /// Whether each of `UI_SCALES` fits this screen's work area.
    pub scale_fits: [bool; 5],
    /// What the updater last reported.
    pub update: updater::View,
}

/// "A", "A and B", "A, B and C".
pub fn join_names<S: AsRef<str>>(names: &[S]) -> String {
    match names {
        [] => String::new(),
        [one] => one.as_ref().to_string(),
        [rest @ .., last] => {
            format!(
                "{} and {}",
                rest.iter().map(|s| s.as_ref()).collect::<Vec<_>>().join(", "),
                last.as_ref()
            )
        }
    }
}

/// A19: bars, tone (1 fast, 2 a little slow, 3 slow) and word for a time.
pub fn speed(ms: u32) -> (i32, i32, &'static str) {
    match ms {
        0..200 => (3, 1, "Fast"),
        200..500 => (2, 2, "A little slow"),
        _ => (1, 3, "Slow"),
    }
}

impl Model {
    fn method_fails(&self, i: usize) -> Vec<String> {
        let m = &self.methods[i];
        self.tests
            .iter()
            .filter(|t| m.fails.contains(&t.domain))
            .map(|t| short_name(&t.domain))
            .collect()
    }

    pub fn scale_index(&self) -> usize {
        let k = self.scale_pending.unwrap_or(self.ui_scale);
        UI_SCALES.iter().position(|&s| s == k).unwrap_or(1)
    }

    /// Best method can start a search here (D-k): Off, Connected, Some fail or No method works, with test sites.
    fn can_find_here(&self) -> bool {
        !self.tests.is_empty()
            && matches!(
                self.state,
                UiState::Off | UiState::Connected | UiState::SomeFail | UiState::Trouble
            )
    }
}

fn panel(icon: &str, tone: Kind, title: &str, text: &str) -> Panel {
    Panel {
        shown: true,
        icon: icon.into(),
        tone,
        title: title.into(),
        text: text.into(),
        ..Default::default()
    }
}

fn with_primary(mut p: Panel, label: &str, action: &str) -> Panel {
    p.primary = label.into();
    p.primary_action = action.into();
    p
}

fn ring(text: String) -> Panel {
    Panel {
        shown: true,
        ring: true,
        tone: Kind::Info,
        title: "Setting up".into(),
        text: text.into(),
        ..Default::default()
    }
}

/// The main window for the model's state: the round-button layout or a panel, then the dock.
pub fn front(m: &Model) -> Front {
    use UiState::*;
    let mut f = Front {
        look: Look::Off,
        progress: -1.0,
        dock: true,
        ..Default::default()
    };
    let note = |f: &mut Front, text: &str, action: &str| {
        f.note = text.into();
        f.note_action = action.into();
    };
    match &m.state {
        SetupDriver => {
            let mut p = with_primary(
                panel(
                    "shield",
                    Kind::Info,
                    "Raasta needs a network driver",
                    "Raasta uses WinDivert, a free Windows driver, to change how your web traffic leaves this PC. \
                     Some antivirus apps warn about it. Nothing changes until you continue.",
                ),
                "Continue",
                "continue",
            );
            p.secondary = "Not now".into();
            p.secondary_action = "not-now".into();
            f.panel = p;
            f.dock = false;
        }
        SetupDownload { done_mb, total_mb } => {
            f.panel = ring(format!("Downloading the engine · {done_mb:.1} of {total_mb:.1} MB"));
            f.progress = done_mb / total_mb;
        }
        SetupVerify => {
            f.panel = ring("Checking the files".into());
            f.indeterminate = true;
        }
        SetupQuick { tried, total } => {
            f.panel = ring(format!("Finding a method that works · {tried} tried"));
            f.progress = *tried as f32 / (*total).max(1) as f32;
        }
        Off => f.state = "Off".into(),
        Connecting => {
            f.state = "Connecting…".into();
            f.look = Look::Busy;
        }
        FallingBack => {
            f.state = "Connecting…".into();
            f.line = "Trying another method".into();
            f.look = Look::Busy;
        }
        Connected => {
            f.state = "Connected".into();
            f.look = Look::On;
        }
        SomeFail | Trouble => {
            f.state = "Connected".into();
            f.look = Look::On;
            note(&mut f, "Some test sites don't open", "tests");
        }
        NoMethod => {
            f.state = "On".into();
            f.look = Look::On;
            note(&mut f, "No method chosen", "tests");
        }
        NoInternet => {
            f.state = "No internet".into();
            f.line = "Raasta will try again when you're back online".into();
            f.look = Look::On;
        }
        Searching {
            tested,
            total,
            minutes_left,
            ..
        } => {
            f.state = "Searching…".into();
            f.line = format!("{tested} of {total} methods tested · about {minutes_left} min left").into();
            f.look = Look::Busydis;
            f.cancel = true;
            f.progress = *tested as f32 / (*total).max(1) as f32;
        }
        Conflict => {
            f.panel = with_primary(
                panel(
                    "warn",
                    Kind::Error,
                    "Another bypass app is running",
                    "zapret2-gui is running. Raasta can't start while it does.",
                ),
                "Stop it for me",
                "stop",
            );
            f.panel.howto_bold = m.foreign.clone().into();
        }
        CouldntDownload => {
            f.panel = with_primary(
                panel(
                    "error",
                    Kind::Error,
                    "Couldn't download the engine",
                    "Check your internet, then try again. Nothing was changed.",
                ),
                "Retry",
                "retry",
            )
        }
        Antivirus => {
            f.panel = with_primary(
                panel(
                    "error",
                    Kind::Error,
                    "Your antivirus removed a file",
                    "Restore WinDivert64.sys from quarantine, then press Retry.",
                ),
                "Retry",
                "retry",
            )
        }
        Damaged => {
            f.panel = with_primary(
                panel(
                    "error",
                    Kind::Error,
                    "The engine files are damaged",
                    "Nothing was changed. Retry downloads them again.",
                ),
                "Retry",
                "retry",
            )
        }
        NoBypassNeeded => {
            f.state = "Not needed".into();
            note(&mut f, "Your test sites already open", "tests");
        }
        NoTestSites => {
            f.state = "On".into();
            f.look = Look::On;
            note(&mut f, "Not checked: add test sites", "add-tests");
        }
        NotSetUp => {
            f.panel = with_primary(
                panel("shield", Kind::None, "Not set up", "Raasta needs the driver to work."),
                "Set up now",
                "set-up",
            )
        }
    }
    f.label = match (&m.state, f.look) {
        (NoBypassNeeded, _) => "Turn on anyway",
        (Searching { .. }, _) => "",
        (_, Look::On) => "Disconnect",
        (_, Look::Busy) => "Cancel",
        _ => "Connect",
    }
    .into();
    f.can_find = m.can_find_here();
    f.find_due = f.can_find && (m.find_due || m.state == Trouble);
    f
}

/// The dialogs: "find" (Find the best method?) and "stop" (Stop zapret2-gui?).
pub fn dialog(m: &Model, action: &str) -> Dialog {
    let n = m.methods.len();
    let (title, text, primary) = match action {
        "stop" => (
            "Stop zapret2-gui?",
            "This ends zapret2-gui's engine. zapret2-gui itself stays installed. Then Raasta connects.".to_string(),
            "Stop it and connect",
        ),
        _ if m.state.live() => (
            "Find the best method?",
            format!(
                "Raasta tests {n} methods, about 5–10 minutes. Meanwhile blocked sites won't open, and other sites \
                 may drop for a few seconds now and then. Raasta turns back on with the best one when it finishes."
            ),
            "Find the best method",
        ),
        _ => (
            "Find the best method?",
            format!(
                "Raasta tests {n} methods, about 5–10 minutes. Other sites may drop for a few seconds now and \
                 then. Raasta stays off afterwards."
            ),
            "Find the best method",
        ),
    };
    Dialog {
        shown: true,
        title: title.into(),
        text: text.into(),
        primary: primary.into(),
        action: action.into(),
    }
}

/// The tray: badge, tooltip, the Connect/Disconnect item and why it's unavailable ("" = available).
pub fn tray(m: &Model) -> (Badge, String, &'static str, &'static str) {
    use UiState::*;
    let (badge, tip) = match &m.state {
        Off => (Badge::Off, "Off"),
        Connecting | FallingBack => (Badge::Busy, "Connecting"),
        Connected => (Badge::Check, "Connected"),
        SomeFail | Trouble => (Badge::Warning, "Connected, some sites don't open"),
        NoInternet => (Badge::Off, "No internet"),
        Searching { .. } => (Badge::Busy, "Searching"),
        Conflict => (Badge::Error, "Can't connect"),
        CouldntDownload | Antivirus | Damaged => (Badge::Error, "Not installed"),
        NoBypassNeeded => (Badge::Off, "Not needed"),
        NoTestSites => (Badge::Busy, "On (not checked)"),
        NoMethod => (Badge::Busy, "On (no method)"),
        NotSetUp => (Badge::Off, "Not set up"),
        SetupDriver | SetupDownload { .. } | SetupVerify | SetupQuick { .. } => (Badge::Busy, "Setting up"),
    };
    let reason = match &m.state {
        Searching { .. } => "searching…",
        Conflict => "stop zapret2-gui first",
        s if s.setup_pending() => "setup not finished",
        _ => "",
    };
    (
        badge,
        format!("Raasta · {tip}"),
        if m.state.live() { "Disconnect" } else { "Connect" },
        reason,
    )
}

fn using(m: &Model) -> Using {
    use UiState::*;
    let u = |label: &str, name: &str, bars: i32, tone: i32, words: &str| Using {
        label: label.into(),
        name: name.into(),
        bars,
        tone,
        words: words.into(),
        pinned: false,
    };
    let s = &m.state;
    if s.setup_pending() {
        return u("Using", "No method yet", 0, 4, "Available after setup");
    }
    if s.searching() {
        return u("Using", "None while searching", 0, 4, "Searching");
    }
    if m.none_pinned {
        let mut out = u("Using", "None", 0, 4, "No bypass");
        out.pinned = true;
        return out;
    }
    let Some(method) = m.methods.get(m.pinned.unwrap_or(m.in_use)) else {
        return u("Using", "No method yet", 0, 4, "Available after setup");
    };
    let name = method.name.as_str();
    let mut out = match s {
        Off | NoBypassNeeded | Conflict => u("Will use", name, 0, 4, "Off"),
        Connecting | FallingBack => u("Using", name, 0, 4, "Checking…"),
        NoInternet => u("Using", name, 0, 4, "No internet"),
        Trouble => u("Using", name, 0, 3, "Doesn't open your sites"),
        NoTestSites => u("Using", name, 0, 4, "Not checked"),
        _ if !m.failing.is_empty() => {
            let n = m.tests.iter().filter(|t| !t.checking).count();
            let f = m
                .failing
                .iter()
                .filter(|d| m.tests.iter().any(|t| &t.domain == *d))
                .count();
            u("Using", name, 0, 4, &format!("Opens {} of {n}", n.saturating_sub(f)))
        }
        _ => match method.ms {
            Some(ms) => {
                let (bars, tone, word) = speed(ms);
                u("Using", name, bars, tone, &format!("{word} · {ms} ms"))
            }
            None => u("Using", name, 0, 4, "Not checked"),
        },
    };
    out.pinned = m.pinned.is_some();
    out
}

/// D-m: one short line and the full sentence for what a check found.
fn verdict_tile(out: &mut Tile, v: Verdict) {
    let (mark, mark_tone, text, tone, hint) = match v {
        Verdict::Opens { code, .. } if code >= 500 => (
            "dot",
            2,
            format!("Site error · {code}"),
            2,
            format!("The site answered HTTP {code}: it has a problem of its own. Raasta got through, so this counts as open."),
        ),
        Verdict::Opens { code, tls_ms } => {
            let (_, tone, _) = speed(tls_ms);
            (
                "dot",
                tone,
                format!("Opens · {code} · {tls_ms} ms"),
                tone,
                format!(
                    "Opens. The site answered HTTP {code} in {tls_ms} ms. Any answer, 403 included, means Raasta got through."
                ),
            )
        }
        Verdict::Cut => (
            "x",
            3,
            "Connection cut".into(),
            3,
            "Doesn't open: the connection was cut after it started. Another method may open it.".into(),
        ),
        Verdict::DnsBlock => (
            "x",
            3,
            "DNS block".into(),
            3,
            "Doesn't open: your provider gives a false address for this site. No method can fix this.".into(),
        ),
        Verdict::NoConnection => (
            "x",
            3,
            "No connection".into(),
            3,
            "Doesn't open: no connection at all. The site may be down, or its address is blocked. No method can fix \
             this."
                .into(),
        ),
        Verdict::Fails => ("x", 3, "Doesn't open".into(), 3, String::new()),
    };
    out.mark = mark.into();
    out.mark_tone = mark_tone;
    out.text = text.into();
    out.text_tone = tone;
    out.hint = hint.into();
}

fn tile(m: &Model, t: &TestSite) -> Tile {
    use UiState::*;
    let s = &m.state;
    let mut out = Tile {
        name: short_name(&t.domain).into(),
        domain: t.domain.clone().into(),
        ..Default::default()
    };
    let mut plain = |mark: &str, text: &str| {
        out.mark = mark.into();
        out.text = text.into();
    };
    if t.checking {
        plain("checking", "Checking…");
    } else if matches!(s, NoInternet) {
        plain("idle", "No internet");
    } else if s.searching() && t.blocked {
        plain("checking", "Being tested");
    } else if matches!(s, Connecting | FallingBack) && t.blocked {
        plain("checking", "Checking…");
    } else if let Some(v) = t.seen {
        verdict_tile(&mut out, v);
    } else {
        plain("idle", "Not checked yet");
    }
    out
}

/// Choose ▾'s groups, in order: 0 opens every test site, 1 doesn't (or there are no test sites), 2 not tested yet.
/// `n` is the number of test sites. The controller sorts its rows the same way, so row indexes match.
pub fn group(m: &Method, n: usize) -> u8 {
    if n == 0 {
        1
    } else if !m.tested {
        2
    } else if m.fails.is_empty() {
        0
    } else {
        1
    }
}

fn methods(m: &Model) -> Vec<MethodRow> {
    let n = m.tests.len();
    let row = |i: usize| {
        let method = &m.methods[i];
        let fails = m.method_fails(i);
        let mut r = MethodRow {
            name: method.name.clone().into(),
            pinned: m.pinned == Some(i),
            selected: m.pinned == Some(i) || (m.pinned.is_none() && !m.none_pinned && i == m.in_use && m.state.live()),
            ..Default::default()
        };
        let group = group(method, n);
        if n == 0 {
            r.detail = "Not checked: no test sites".into();
        } else if group == 0 {
            r.detail = format!("Opens all {n}").into();
            if let Some(ms) = method.ms {
                let (bars, tone, _) = speed(ms);
                r.ms = format!("{ms} ms").into();
                r.bars = bars;
                r.tone = tone;
            }
        } else if group == 1 {
            let verb = if fails.len() > 1 { "don't" } else { "doesn't" };
            r.detail = format!("Opens {} of {n} · {} {verb} open", n - fails.len(), join_names(&fails)).into();
        }
        (group, r)
    };
    let all: Vec<(u8, MethodRow)> = (0..m.methods.len()).map(row).collect();
    let mut out = Vec::with_capacity(all.len());
    for (want, heading) in [(0, "Open all your test sites"), (1, "Don't open all of them"), (2, "")] {
        let group: Vec<MethodRow> = all.iter().filter(|(g, _)| *g == want).map(|(_, r)| r.clone()).collect();
        let count = group.len();
        for (k, mut r) in group.into_iter().enumerate() {
            if k == 0 && !heading.is_empty() {
                r.heading = format!("{heading} ({count})").into();
            }
            out.push(r);
        }
    }
    out
}

fn site_rows(m: &Model) -> Vec<SiteRow> {
    let note = |d: &str| {
        m.site_notes
            .iter()
            .find(|(s, _)| s == d)
            .map(|(_, n)| n.as_str())
            .unwrap_or("")
    };
    let row = |d: &str| SiteRow {
        domain: d.into(),
        note: note(d).into(),
        note_tone: 0,
        auto: false,
    };
    match m.mode {
        Mode::AllExcept => m.sites_except.iter().map(|d| row(d)).collect(),
        Mode::Only => m
            .tests
            .iter()
            .filter(|t| t.blocked && !m.sites_only.contains(&t.domain))
            .map(|t| SiteRow {
                domain: t.domain.clone().into(),
                note: "added automatically (test site)".into(),
                note_tone: 0,
                auto: true,
            })
            .chain(m.sites_only.iter().map(|d| row(d)))
            .collect(),
    }
}

fn scales(m: &Model) -> Vec<Choice> {
    UI_SCALES
        .iter()
        .zip(m.scale_fits)
        .map(|(&k, fits)| {
            let mut text = format!("{k}×");
            if k == 1.0 {
                text.push_str(" (default)");
            }
            if !fits {
                text.push_str(" (too big for this screen)");
            }
            Choice {
                text: text.into(),
                enabled: fits,
            }
        })
        .collect()
}

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

/// Pushes the model into Preferences.
pub fn render_prefs(ui: &PrefsWindow, m: &Model) {
    use slint::ComponentHandle;
    let d = ui.global::<PrefsData>();
    let s = &m.state;
    d.set_using(using(m));
    d.set_pick_note(match (m.pick_note, m.pinned) {
        (true, Some(i)) => format!("This method doesn't open {}.", join_names(&m.method_fails(i))).into(),
        _ => SharedString::new(),
    });
    d.set_tiles(model(m.tests.iter().map(|t| tile(m, t)).collect()));
    d.set_add_note(m.add_note.clone().into());
    d.set_can_find(!s.setup_pending() && *s != UiState::Conflict && !m.tests.is_empty() && !s.searching());
    d.set_can_choose(!s.setup_pending() && !s.searching());
    d.set_can_check(!m.tests.is_empty() && !s.searching() && !s.connecting());
    d.set_methods(model(methods(m)));
    d.set_none_pinned(m.none_pinned);
    let pinned = m.pinned.is_some() || m.none_pinned;
    d.set_fallback(m.fallback && !pinned);
    d.set_pinned(pinned);
    match s {
        UiState::Searching {
            tested,
            total,
            minutes_left,
            ..
        } => {
            d.set_search_line(format!("{tested} of {total} methods tested · about {minutes_left} min left").into());
            d.set_search_progress(*tested as f32 / (*total).max(1) as f32);
        }
        _ => d.set_search_line(SharedString::new()),
    }
    d.set_mode(if m.mode == Mode::Only { 1 } else { 0 });
    d.set_sites(model(site_rows(m)));
    d.set_sites_note(m.sites_note.clone().into());
    d.set_sites_note_tone(if m.sites_note_error { 3 } else { 0 });
    d.set_start_with_windows(m.start_with_windows);
    d.set_system_accent(m.system_accent);
    d.set_check_index(CHECK_MINUTES.iter().position(|&c| c == m.check_minutes).unwrap_or(2) as i32);
    d.set_remind_index(REMIND_DAYS.iter().position(|&r| r == m.remind_days).unwrap_or(2) as i32);
    d.set_scales(model(scales(m)));
    d.set_scale_index(m.scale_index() as i32);
    d.set_scale_pending(m.scale_pending.is_some());
    let news = updates::news(&m.update);
    d.set_version(env!("CARGO_PKG_VERSION").into());
    d.set_update_kind(news.kind);
    d.set_update_title(news.title.into());
    d.set_update_message(news.message.into());
    d.set_check_result(news.row.into());
    d.set_updatable(m.update.installed);
    d.set_automatic(m.update.automatic);
    d.set_checking(m.update.check == updater::Check::Checking);
}

/// The mock's sample data: the eight default test sites, 33 methods.
pub fn sample(state: UiState) -> Model {
    let (da, pr, yt) = ("www.deviantart.com", "proton.me", "www.youtube.com");
    let mut tests: Vec<TestSite> = [
        ("www.google.com", false, 64, 200),
        (yt, false, 340, 200),
        ("discord.com", false, 71, 200),
        ("x.com", false, 120, 200),
        ("www.wikipedia.org", false, 150, 200),
        ("archlinux.org", false, 290, 200),
        (da, true, 182, 403),
        (pr, true, 260, 200),
    ]
    .iter()
    .map(|&(d, blocked, tls_ms, code)| TestSite {
        domain: d.into(),
        blocked,
        seen: Some(Verdict::Opens { code, tls_ms }),
        checking: false,
    })
    .collect();
    let method = |name: &str, ms: Option<u32>, fails: &[&str]| Method {
        name: name.into(),
        ms,
        fails: fails.iter().map(|s| s.to_string()).collect(),
        tested: true,
    };
    let mut methods = vec![
        method("PTCL fake (md5)", Some(182), &[]),
        method("PTCL hostfakesplit (md5)", Some(195), &[]),
        method("kinlay0 DOUBLE FAKE ALT", Some(240), &[]),
        method("PTCL fakedsplit (md5)", Some(251), &[]),
        method("kinlay0 EXP2", Some(540), &[]),
        method("kinlay0 SIMPLE FAKE ALT3", Some(210), &[da]),
        method("zapret2 multisplit", None, &[da, pr]),
    ];
    for k in 8..=33 {
        let group = if k % 3 == 0 { "zapret2" } else { "kinlay0" };
        let fails: &[&str] = if k < 20 {
            &[pr]
        } else if [23, 31].contains(&k) {
            &[da, pr, yt]
        } else {
            &[da, pr]
        };
        methods.push(method(&format!("{group} catalogue method {k}"), None, fails));
    }
    let mut failing = Vec::new();
    match &state {
        UiState::SomeFail => failing.push(da.to_string()),
        UiState::Trouble => {
            failing = vec![da.into(), pr.into()];
            for m in methods.iter_mut().take(5) {
                m.fails = failing.clone();
            }
        }
        UiState::NoTestSites => tests.clear(),
        UiState::NoBypassNeeded => tests.iter_mut().for_each(|t| t.blocked = false),
        _ => {}
    }
    // Off and before setup, a blocked site doesn't open; on, the failing ones don't.
    let on = state.live() && state != UiState::NoMethod;
    for t in &mut tests {
        if t.blocked && (!on || failing.contains(&t.domain)) {
            t.seen = Some(Verdict::Cut);
        }
        if state.setup_pending() {
            t.seen = None;
        }
    }
    Model {
        none_pinned: state == UiState::NoMethod,
        state,
        tests,
        methods,
        in_use: 0,
        pinned: None,
        pick_note: false,
        failing,
        fallback: true,
        mode: Mode::AllExcept,
        sites_except: vec![
            "www.hbl.com".into(),
            "www.nadra.gov.pk".into(),
            "www.meezanbank.com".into(),
        ],
        sites_only: vec![
            "images-wixmp-ed30a86b8c4ca887773594c2.wixmp.com".into(),
            "st.deviantart.net".into(),
        ],
        site_notes: Vec::new(),
        sites_note: String::new(),
        sites_note_error: false,
        add_note: String::new(),
        foreign: "winws.exe".into(),
        start_with_windows: false,
        check_minutes: 60,
        remind_days: Some(15),
        find_due: true,
        system_accent: false,
        ui_scale: 1.0,
        scale_pending: None,
        scale_fits: [true; 5],
        update: updates::sample("").expect("a sample"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_speeds_follow_the_spec() {
        assert_eq!(join_names(&["DeviantArt"]), "DeviantArt");
        assert_eq!(join_names(&["DeviantArt", "X"]), "DeviantArt and X");
        assert_eq!(join_names(&["A", "B", "C"]), "A, B and C");
        assert_eq!(speed(199), (3, 1, "Fast"));
        assert_eq!(speed(200), (2, 2, "A little slow"));
        assert_eq!(speed(499).2, "A little slow");
        assert_eq!(speed(500), (1, 3, "Slow"));
    }

    #[test]
    fn every_state_name_parses_and_has_a_tray_tip() {
        for name in UiState::NAMES {
            let s = UiState::from_name(name).unwrap_or_else(|| panic!("{name}"));
            let m = sample(s);
            let f = front(&m);
            assert!(!f.state.is_empty() || f.panel.shown, "{name}");
            assert!(tray(&m).1.starts_with("Raasta · "));
        }
        assert_eq!(front(&sample(UiState::NoTestSites)).state, "On");
    }

    #[test]
    fn view_setup_is_one_grey_line_on_a_ring_with_no_bubble_else_first_start_looks_like_a_wizard() {
        let f = front(&sample(UiState::SetupQuick { tried: 3, total: 33 }));
        assert!(f.panel.shown && f.panel.ring);
        assert_eq!(f.panel.title, "Setting up");
        assert_eq!(f.panel.text, "Finding a method that works · 3 tried");
        assert!(f.panel.primary.is_empty() && f.line.is_empty() && f.note.is_empty());
        assert!((f.progress - 3.0 / 33.0).abs() < 1e-6);
        assert!(front(&sample(UiState::SetupVerify)).indeterminate);
        // The driver notice is the one screen without the dock.
        assert!(!front(&sample(UiState::SetupDriver)).dock);
        assert!(front(&sample(UiState::SetupVerify)).dock);
    }

    #[test]
    fn view_find_is_enabled_only_where_a_search_can_start_and_dotted_only_when_due_else_the_reminder_nags() {
        for (s, can) in [
            (UiState::Off, true),
            (UiState::Connected, true),
            (UiState::SomeFail, true),
            (UiState::Trouble, true),
            (UiState::Connecting, false),
            (UiState::NoInternet, false),
            (UiState::NoMethod, false),
            (UiState::NoBypassNeeded, false),
            (UiState::Conflict, false),
            (UiState::SetupVerify, false),
            (UiState::NoTestSites, false),
        ] {
            let mut m = sample(s.clone());
            m.find_due = true;
            let f = front(&m);
            assert_eq!(f.can_find, can, "{s:?}");
            assert_eq!(f.find_due, can, "{s:?}");
            m.find_due = false;
            assert_eq!(
                front(&m).find_due,
                s == UiState::Trouble,
                "{s:?}: only Trouble is due without the rule"
            );
        }
        let mut m = sample(UiState::Off);
        m.tests.clear();
        assert!(!front(&m).can_find, "no test sites: no search (A7)");
    }

    #[test]
    fn view_tiles_say_why_a_site_does_not_open_and_count_5xx_as_open_else_a_site_error_reads_as_blocked() {
        let mut m = sample(UiState::Connected);
        let mut t = m.tests[0].clone();
        t.seen = Some(Verdict::Opens { code: 503, tls_ms: 90 });
        let r = tile(&m, &t);
        assert_eq!((r.mark.as_str(), r.text.as_str()), ("dot", "Site error · 503"));
        t.seen = Some(Verdict::Opens { code: 403, tls_ms: 182 });
        assert_eq!(tile(&m, &t).text, "Opens · 403 · 182 ms");
        t.seen = Some(Verdict::DnsBlock);
        let r = tile(&m, &t);
        assert_eq!((r.mark.as_str(), r.text.as_str()), ("x", "DNS block"));
        assert!(r.hint.contains("No method can fix this"));
        m.state = UiState::NoInternet;
        assert_eq!(tile(&m, &t).text, "No internet");
    }
}
