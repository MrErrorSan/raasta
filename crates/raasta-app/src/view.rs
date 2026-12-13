//! The view layer: a [`Model`] (the UI state plus the data Preferences shows) turned into the Slint properties of
//! both windows and the tray. Every string here is UI-SPEC's, word for word. The controller owns a `Model`, changes
//! it, and calls `App::render`.

use raasta_core::config::{Mode, CHECK_MINUTES, UI_SCALES};
use raasta_core::domains::short_name;
use slint::{ModelRc, SharedString, VecModel};

use crate::tray::Badge;
use crate::{Choice, Dialog, Front, Kind, Look, Message, MethodRow, PrefsData, PrefsWindow, SiteRow, Tile, Using};

/// One row of UI-SPEC's state table, plus the first-start steps.
#[derive(Clone, Debug, PartialEq)]
pub enum UiState {
    SetupDriver,
    SetupDownload {
        done_mb: f32,
        total_mb: f32,
    },
    SetupVerify,
    SetupRank {
        tested: u32,
        total: u32,
    },
    Off,
    Connecting,
    FallingBack,
    Connected,
    SomeFail {
        recheck: Recheck,
    },
    Switched,
    Trouble,
    TroubleSwitchingOff,
    NoInternet {
        last_worked: String,
    },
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
}

/// "Try again" in Connected, some sites fail: not pressed, checking, or done ("Checked again: …").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recheck {
    No,
    Checking,
    Done,
}

impl UiState {
    /// The `--ui-state` names, one per state.
    pub const NAMES: [&'static str; 22] = [
        "setup-driver",
        "setup-download",
        "setup-verify",
        "setup-rank",
        "off",
        "connecting",
        "falling-back",
        "connected",
        "some-fail",
        "switched",
        "trouble",
        "trouble-off",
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
            "setup-rank" => UiState::SetupRank { tested: 12, total: 40 },
            "off" => UiState::Off,
            "connecting" => UiState::Connecting,
            "falling-back" => UiState::FallingBack,
            "connected" => UiState::Connected,
            "some-fail" => UiState::SomeFail { recheck: Recheck::No },
            "switched" => UiState::Switched,
            "trouble" => UiState::Trouble,
            "trouble-off" => UiState::TroubleSwitchingOff,
            "no-internet" => UiState::NoInternet {
                last_worked: "18:44".into(),
            },
            "searching" => UiState::Searching {
                tested: 17,
                total: 40,
                minutes_left: 4,
                from_on: true,
            },
            "searching-off" => UiState::Searching {
                tested: 17,
                total: 40,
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
            _ => return None,
        })
    }

    /// The engine is running (Disconnect is the action).
    pub fn live(&self) -> bool {
        matches!(
            self,
            UiState::Connecting
                | UiState::FallingBack
                | UiState::Connected
                | UiState::SomeFail { .. }
                | UiState::Switched
                | UiState::Trouble
                | UiState::TroubleSwitchingOff
                | UiState::NoInternet { .. }
                | UiState::NoTestSites
        )
    }

    fn setup_pending(&self) -> bool {
        matches!(
            self,
            UiState::SetupDriver
                | UiState::SetupDownload { .. }
                | UiState::SetupVerify
                | UiState::SetupRank { .. }
                | UiState::CouldntDownload
                | UiState::Antivirus
                | UiState::Damaged
                | UiState::NotSetUp
        )
    }

    fn searching(&self) -> bool {
        matches!(self, UiState::Searching { .. } | UiState::SetupRank { .. })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TestSite {
    pub domain: String,
    /// Baseline: blocked without Raasta.
    pub blocked: bool,
    pub ms: Option<u32>,
    /// Right after Add: "Checking…".
    pub checking: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Method {
    /// The UI name ("PTCL fake (md5)").
    pub name: String,
    pub ms: Option<u32>,
    /// Test sites it didn't open in the last search.
    pub fails: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub state: UiState,
    pub tests: Vec<TestSite>,
    /// Rank order.
    pub methods: Vec<Method>,
    pub in_use: usize,
    pub pinned: Option<usize>,
    /// A failing method was just picked: the Keep / Undo note shows.
    pub pick_note: bool,
    /// Test sites the current method doesn't open now (Connected with failures, Trouble).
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
    /// The foreign engine's process name (Conflict details).
    pub foreign: String,
    pub start_with_windows: bool,
    pub check_minutes: u32,
    pub ui_scale: f32,
    pub scale_pending: Option<f32>,
    /// Whether each of `UI_SCALES` fits this screen's work area.
    pub scale_fits: [bool; 5],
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
    fn names(&self, pick: impl Fn(&TestSite) -> bool) -> Vec<String> {
        self.tests
            .iter()
            .filter(|t| pick(t))
            .map(|t| short_name(&t.domain))
            .collect()
    }

    /// `<sites>`: the blocked test sites' short names, or "Your sites".
    fn blocked_names(&self) -> String {
        let n = join_names(&self.names(|t| t.blocked));
        if n.is_empty() {
            "Your sites".into()
        } else {
            n
        }
    }

    fn failing_names(&self) -> Vec<String> {
        self.names(|t| self.failing.contains(&t.domain))
    }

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
}

fn is_are(names: &str) -> &'static str {
    if names.contains(" and ") {
        "are"
    } else {
        "is"
    }
}

fn message(kind: Kind, title: &str, text: &str) -> Message {
    Message {
        shown: true,
        kind,
        title: title.into(),
        text: text.into(),
        primary_enabled: true,
        ..Default::default()
    }
}

fn with_primary(mut m: Message, label: &str, action: &str) -> Message {
    m.primary = label.into();
    m.primary_action = action.into();
    m
}

/// The main window: state, line, button, bar and message for the model's state.
pub fn front(m: &Model) -> Front {
    use UiState::*;
    let sites = m.blocked_names();
    let (state, line, look, msg) = match &m.state {
        SetupDriver => (
            "Setting up",
            String::new(),
            Look::Dis,
            with_primary(
                message(
                    Kind::Info,
                    "Raasta needs a network driver",
                    "Raasta uses WinDivert, a free Windows driver, to change how your web traffic leaves this PC. \
                     Some antivirus apps warn about it. Nothing is downloaded until you continue.",
                ),
                "Continue",
                "continue",
            ),
        ),
        SetupDownload { done_mb, total_mb } => (
            "Setting up",
            format!("Downloading the engine · {done_mb:.1} of {total_mb:.1} MB"),
            Look::Busydis,
            setup_msg(1),
        ),
        SetupVerify => ("Setting up", "Checking the files".into(), Look::Busydis, setup_msg(2)),
        SetupRank { tested, total } => (
            "Setting up",
            format!("Finding the best method · {tested} of {total} tested"),
            Look::Busydis,
            setup_msg(3),
        ),
        Off => ("Off", format!("Turn on to open {sites}"), Look::Off, Message::default()),
        Connecting => ("Connecting…", String::new(), Look::Busy, Message::default()),
        FallingBack => (
            "Connecting…",
            "Trying another method".into(),
            Look::Busy,
            Message::default(),
        ),
        Connected => ("Connected", format!("{sites} open"), Look::On, Message::default()),
        SomeFail { recheck } => {
            let failing = m.failing_names();
            let opens = join_names(&m.names(|t| t.blocked && !m.failing.contains(&t.domain)));
            let verb = if failing.len() > 1 { "don't" } else { "doesn't" };
            let again = if *recheck == Recheck::Done {
                "Checked again: "
            } else {
                ""
            };
            let text = format!("{again}{} {verb} open with this method", join_names(&failing));
            let mut msg = message(Kind::Warning, "Not all your test sites open", &text);
            msg.primary = if *recheck == Recheck::Checking {
                "Checking…"
            } else {
                "Try again"
            }
            .into();
            msg.primary_action = "recheck".into();
            msg.primary_enabled = *recheck != Recheck::Checking;
            msg.secondary = "Find the best method".into();
            msg.secondary_action = "find".into();
            let line = if opens.is_empty() {
                String::new()
            } else {
                format!("{opens} open")
            };
            ("Connected", line, Look::On, msg)
        }
        Switched => (
            "Connected",
            format!("{sites} open again · method switched"),
            Look::On,
            Message::default(),
        ),
        Trouble => (
            "Sites don't open",
            format!("{sites} {} blocked again", is_are(&sites)),
            Look::On,
            with_primary(
                message(
                    Kind::Warning,
                    "Your provider may have changed how it blocks",
                    "None of the methods that worked open your sites now.",
                ),
                "Find the best method",
                "find",
            ),
        ),
        TroubleSwitchingOff => {
            let failing = join_names(&m.failing_names());
            (
                "Sites don't open",
                format!("{failing} {} blocked again", is_are(&failing)),
                Look::On,
                with_primary(
                    message(
                        Kind::Warning,
                        "Automatic switching is off",
                        "Raasta is waiting for you before it changes the method.",
                    ),
                    "Try the next method",
                    "try-next",
                ),
            )
        }
        NoInternet { last_worked } => (
            "No internet",
            "Raasta will try again when you're back online".into(),
            Look::On,
            message(
                Kind::Info,
                "No internet connection",
                &format!("Check your Wi-Fi or cable. Raasta last worked at {last_worked}."),
            ),
        ),
        Searching {
            tested,
            total,
            minutes_left,
            from_on,
        } => (
            "Searching…",
            format!("{tested} of {total} methods tested · about {minutes_left} min left"),
            Look::Busydis,
            with_primary(
                message(
                    Kind::Info,
                    "Protection is off while it searches",
                    if *from_on {
                        "Raasta turns back on with the best method."
                    } else {
                        "Raasta stays off afterwards."
                    },
                ),
                "Cancel",
                "cancel-search",
            ),
        ),
        Conflict => {
            let mut msg = with_primary(
                message(
                    Kind::Error,
                    "zapret2-gui is running",
                    "Raasta can't start while it does.",
                ),
                "Stop it for me",
                "stop",
            );
            msg.link = "How to stop it yourself".into();
            // "In Task Manager, open Details, select **winws.exe** and press End task."
            msg.more = "In Task Manager, open Details, select ".into();
            msg.more_bold = m.foreign.clone().into();
            msg.more_after = " and press End task.".into();
            ("Can't connect", "Another bypass app is running".into(), Look::Dis, msg)
        }
        CouldntDownload => (
            "Not installed",
            "Couldn't download the engine".into(),
            Look::Dis,
            with_primary(
                message(
                    Kind::Error,
                    "Check your internet",
                    "Raasta couldn't reach GitHub to download the engine. Nothing was changed.",
                ),
                "Retry",
                "retry",
            ),
        ),
        Antivirus => {
            let mut msg = with_primary(
                message(
                    Kind::Error,
                    "Allow Raasta in your antivirus",
                    "Restore the file from quarantine, then press Retry.",
                ),
                "Retry",
                "retry",
            );
            msg.link = "Details".into();
            msg.more = "The file is WinDivert64.sys, the network driver Raasta uses.".into();
            (
                "Not installed",
                "Your antivirus removed a file Raasta needs".into(),
                Look::Dis,
                msg,
            )
        }
        Damaged => (
            "Not installed",
            "The download was damaged".into(),
            Look::Dis,
            with_primary(
                message(Kind::Error, "Nothing was changed", "Press Retry to download it again."),
                "Retry",
                "retry",
            ),
        ),
        NoBypassNeeded => {
            let all = join_names(&m.names(|_| true));
            let all = if all.is_empty() { "Your sites".to_string() } else { all };
            (
                "Not needed",
                format!("{all} already open without Raasta"),
                Look::Off,
                message(
                    Kind::Info,
                    "Your sites already open on this connection",
                    "Turning Raasta on won't change anything for them.",
                ),
            )
        }
        NoTestSites => (
            "On",
            "Not checked: no test sites".into(),
            Look::On,
            with_primary(
                message(Kind::Warning, "Add a test site so Raasta can check it's working", ""),
                "Add test sites",
                "add-tests",
            ),
        ),
        NotSetUp => (
            "Not set up",
            "Raasta needs the driver to work".into(),
            Look::Dis,
            with_primary(message(Kind::None, "", ""), "Set up now", "set-up"),
        ),
    };
    let mut msg = msg;
    if let SetupDriver = m.state {
        msg.secondary = "Not now".into();
        msg.secondary_action = "not-now".into();
    }
    let label = match (&m.state, look) {
        (NoBypassNeeded, _) => "Turn on anyway",
        (_, Look::On) => "Disconnect",
        (_, Look::Busy) => "Cancel",
        _ => "Connect",
    };
    let (progress, indeterminate) = match &m.state {
        SetupDownload { done_mb, total_mb } => (done_mb / total_mb, false),
        SetupVerify => (-1.0, true),
        SetupRank { tested, total } | Searching { tested, total, .. } => (*tested as f32 / *total as f32, false),
        _ => (-1.0, false),
    };
    Front {
        state: state.into(),
        line: line.into(),
        look,
        label: label.into(),
        progress,
        indeterminate,
        message: msg,
    }
}

fn setup_msg(step: i32) -> Message {
    let mut m = message(
        Kind::Info,
        "Only this once, about 5–8 minutes",
        "Blocked sites won't open until it finishes. You can close this window.",
    );
    m.step = step;
    m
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
                "Blocked sites won't open for about 5–8 minutes while Raasta tests {n} methods. Raasta turns back \
                 on with the best one when it finishes."
            ),
            "Find the best method",
        ),
        _ => (
            "Find the best method?",
            format!(
                "Raasta tests {n} methods, about 5–8 minutes. Protection is off while it searches. Raasta stays \
                 off afterwards."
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
        Connected | Switched => (Badge::Check, "Connected"),
        SomeFail { .. } => (Badge::Warning, "Connected, some sites don't open"),
        Trouble | TroubleSwitchingOff => (Badge::Warning, "Sites don't open"),
        NoInternet { .. } => (Badge::Off, "No internet"),
        Searching { .. } => (Badge::Busy, "Searching"),
        Conflict => (Badge::Error, "Can't connect"),
        CouldntDownload | Antivirus | Damaged => (Badge::Error, "Not installed"),
        NoBypassNeeded => (Badge::Off, "Not needed"),
        NoTestSites => (Badge::Busy, "On (not checked)"),
        NotSetUp => (Badge::Off, "Not set up"),
        SetupDriver | SetupDownload { .. } | SetupVerify | SetupRank { .. } => (Badge::Busy, "Setting up"),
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
    if s.setup_pending() && !s.searching() {
        return u("Using", "No method yet", 0, 4, "Available after setup");
    }
    if s.searching() {
        return u("Using", "None while searching", 0, 4, "Searching");
    }
    let Some(method) = m.methods.get(m.pinned.unwrap_or(m.in_use)) else {
        return u("Using", "No method yet", 0, 4, "Available after setup");
    };
    let name = method.name.as_str();
    let mut out = match s {
        Off | NoBypassNeeded | Conflict => u("Will use", name, 0, 4, "Off"),
        Connecting | FallingBack => u("Using", name, 0, 4, "Checking…"),
        NoInternet { .. } => u("Using", name, 0, 4, "No internet"),
        Trouble | TroubleSwitchingOff => u("Using", name, 0, 3, "Blocked"),
        NoTestSites => u("Using", name, 0, 4, "Not checked"),
        _ if !m.failing.is_empty() => {
            let n = m.tests.iter().filter(|t| !t.checking).count();
            let f = m
                .failing
                .iter()
                .filter(|d| m.tests.iter().any(|t| &t.domain == *d))
                .count();
            u("Using", name, 0, 4, &format!("Opens {} of {n}", n - f))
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

fn tile(m: &Model, t: &TestSite, can_find: bool) -> Tile {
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
    let ms = t.ms.unwrap_or(0);
    let (_, tone, _) = speed(ms);
    let rechecking = matches!(
        s,
        SomeFail {
            recheck: Recheck::Checking
        }
    ) && t.blocked;
    if t.checking || rechecking {
        plain("checking", "Checking…");
    } else if s.setup_pending() && !s.searching() {
        plain("idle", "Not checked yet");
    } else if matches!(s, NoInternet { .. }) {
        plain("idle", "No internet");
    } else if !t.blocked {
        plain("hollow", "Opens without Raasta");
        out.ms = format!("{ms} ms").into();
        out.ms_tone = tone;
    } else if s.searching() {
        plain("checking", "Being tested");
    } else if matches!(s, Connecting | FallingBack) {
        plain("checking", "Checking…");
    } else if matches!(s, Trouble) || m.failing.contains(&t.domain) || !s.live() {
        out.mark = "blocked".into();
        out.text = "Blocked".into();
        out.text_tone = 3;
        out.link = can_find;
    } else {
        out.mark = "dot".into();
        out.mark_tone = tone;
        out.text = format!("Opens · {ms} ms").into();
        out.text_tone = tone;
    }
    out
}

fn methods(m: &Model) -> Vec<MethodRow> {
    let n = m.tests.len();
    let row = |i: usize| {
        let method = &m.methods[i];
        let fails = m.method_fails(i);
        let mut r = MethodRow {
            name: method.name.clone().into(),
            pinned: m.pinned == Some(i),
            selected: m.pinned == Some(i) || (m.pinned.is_none() && i == m.in_use && m.state.live()),
            ..Default::default()
        };
        if fails.is_empty() && n > 0 {
            if let Some(ms) = method.ms {
                let (bars, tone, _) = speed(ms);
                r.detail = format!("{ms} ms").into();
                r.bars = bars;
                r.tone = tone;
            }
        } else {
            r.detail = format!("Opens {} of {n} · {} blocked", n - fails.len(), join_names(&fails)).into();
        }
        (fails.is_empty() && n > 0, r)
    };
    let all: Vec<(bool, MethodRow)> = (0..m.methods.len()).map(row).collect();
    let mut out = Vec::with_capacity(all.len());
    for (want, heading) in [(true, "Open all your test sites"), (false, "Don't open all of them")] {
        let group: Vec<MethodRow> = all.iter().filter(|(p, _)| *p == want).map(|(_, r)| r.clone()).collect();
        let count = group.len();
        for (k, mut r) in group.into_iter().enumerate() {
            if k == 0 {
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
    let can_find = !s.setup_pending() && *s != UiState::Conflict && !m.tests.is_empty() && !s.searching();
    d.set_using(using(m));
    d.set_pick_note(match (m.pick_note, m.pinned) {
        (true, Some(i)) => format!("This method doesn't open {}.", join_names(&m.method_fails(i))).into(),
        _ => SharedString::new(),
    });
    d.set_tiles(model(m.tests.iter().map(|t| tile(m, t, can_find)).collect()));
    d.set_add_note(m.add_note.clone().into());
    d.set_can_find(can_find);
    d.set_can_choose(!s.setup_pending() && !s.searching());
    d.set_methods(model(methods(m)));
    d.set_fallback(m.fallback && m.pinned.is_none());
    d.set_pinned(m.pinned.is_some());
    d.set_mode(if m.mode == Mode::Only { 1 } else { 0 });
    d.set_sites(model(site_rows(m)));
    d.set_sites_note(m.sites_note.clone().into());
    d.set_sites_note_tone(if m.sites_note_error { 3 } else { 0 });
    d.set_start_with_windows(m.start_with_windows);
    d.set_check_index(CHECK_MINUTES.iter().position(|&c| c == m.check_minutes).unwrap_or(1) as i32);
    d.set_scales(model(scales(m)));
    d.set_scale_index(m.scale_index() as i32);
    d.set_scale_pending(m.scale_pending.is_some());
    d.set_version_line(format!("Version {} · GPL-3.0", env!("CARGO_PKG_VERSION")).into());
}

/// The mock's sample data: four test sites, 40 ranked methods.
pub fn sample(state: UiState) -> Model {
    let test = |d: &str, blocked: bool, ms: u32| TestSite {
        domain: d.into(),
        blocked,
        ms: Some(ms),
        checking: false,
    };
    let mut tests = vec![
        test("www.deviantart.com", true, 182),
        test("x.com", true, 620),
        test("www.youtube.com", false, 340),
        test("discord.com", false, 71),
    ];
    let method = |name: &str, ms: Option<u32>, fails: &[&str]| Method {
        name: name.into(),
        ms,
        fails: fails.iter().map(|s| s.to_string()).collect(),
    };
    let (da, x, yt) = ("www.deviantart.com", "x.com", "www.youtube.com");
    let mut methods = vec![
        method("PTCL fake (md5)", Some(182), &[]),
        method("PTCL hostfakesplit (md5)", Some(195), &[]),
        method("kinlay0 DOUBLE FAKE ALT", Some(240), &[]),
        method("PTCL fakedsplit (md5)", Some(251), &[]),
        method("kinlay0 EXP2", Some(540), &[]),
        method("kinlay0 SIMPLE FAKE ALT3", Some(210), &[da]),
        method("zapret2 multisplit", None, &[da, x]),
    ];
    for k in 8..=40 {
        let group = if k % 3 == 0 { "zapret2" } else { "kinlay0" };
        let fails: &[&str] = if k < 20 {
            &[x]
        } else if [23, 31, 37].contains(&k) {
            &[da, x, yt]
        } else {
            &[da, x]
        };
        methods.push(method(&format!("{group} catalogue method {k}"), None, fails));
    }
    let mut failing = Vec::new();
    let mut in_use = 0;
    let mut fallback = true;
    match &state {
        UiState::SomeFail { .. } => failing.push(da.to_string()),
        UiState::Switched => {
            in_use = 1;
            methods[0].fails.push(da.into());
        }
        UiState::Trouble => {
            failing = vec![da.into(), x.into()];
            for m in methods.iter_mut().take(5) {
                m.fails = failing.clone();
            }
        }
        UiState::TroubleSwitchingOff => {
            failing.push(da.into());
            fallback = false;
        }
        UiState::NoTestSites => tests.clear(),
        UiState::NoBypassNeeded => tests.iter_mut().for_each(|t| t.blocked = false),
        _ => {}
    }
    Model {
        state,
        tests,
        methods,
        in_use,
        pinned: None,
        pick_note: false,
        failing,
        fallback,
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
        check_minutes: 5,
        ui_scale: 1.0,
        scale_pending: None,
        scale_fits: [true; 5],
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
            assert!(!front(&m).state.is_empty());
            assert!(tray(&m).1.starts_with("Raasta · "));
        }
        let m = sample(UiState::Off);
        assert_eq!(front(&m).line, "Turn on to open DeviantArt and X");
        assert_eq!(front(&sample(UiState::NoTestSites)).state, "On");
    }
}
