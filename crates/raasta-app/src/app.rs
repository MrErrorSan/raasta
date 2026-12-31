//! The shell: the tray, the two windows (each created on open and dropped on close, so a closed window costs no
//! memory), the app scale (A20), and the one seam to the controller: [`App::on_action`]. On the `--ui-state` path
//! actions move the sample model instead, so every screen can be reached.

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use raasta_core::config::{self, Config, Mode, CHECK_MINUTES, REMIND_DAYS, UI_SCALES};
use raasta_core::domains::{check_add, AddError};
use slint::winit_030::WinitWindowAccessor;
use slint::{ComponentHandle, LogicalSize, PhysicalPosition};

use crate::view::{self, Model, UiState};
use crate::{platform, updates, Dialog, Look, MainWindow, PrefsData, PrefsWindow, Tray};

/// Everything the user can ask for. The controller implements these; the shell only routes them.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Connect,
    Disconnect,
    CancelConnect,
    /// Driver notice: Continue. Also Retry after a setup error.
    StartSetup,
    NotNow,
    /// Not set up: Set up now (back to the driver notice).
    SetUp,
    /// Check now (D-i): every test site, once, with the bypass that's on (or none).
    CheckNow,
    /// Find the best method, confirmed in its dialog.
    FindBest,
    CancelSearch,
    /// Stop it for me, confirmed in its dialog: end the foreign engine, then connect.
    StopForeign,
    PickMethod(usize),
    /// "None" in Choose ▾ (D-h).
    PickNone,
    Unpin,
    Keep,
    Undo,
    AddTestSite(String),
    RemoveTestSite(String),
    RestoreTestSites,
    SetFallback(bool),
    SetMode(Mode),
    AddSite(String),
    RemoveSite(String),
    SetStartWithWindows(bool),
    SetCheckMinutes(u32),
    /// Remind me to find the best method: `Some(0)` always, `None` never (QS6).
    SetRemind(Option<u32>),
    SetSystemAccent(bool),
    OpenConfigFolder,
    Quit,
}

thread_local! {
    static APP: RefCell<Option<Rc<App>>> = const { RefCell::new(None) };
}

/// Runs `f` with the app, if it exists (callbacks can arrive during shutdown).
pub fn with(f: impl FnOnce(&Rc<App>)) {
    if let Some(app) = APP.with(|a| a.borrow().clone()) {
        f(&app);
    }
}

pub fn install(app: Rc<App>) {
    APP.with(|a| *a.borrow_mut() = Some(app));
}

pub fn uninstall() {
    APP.with(|a| a.borrow_mut().take());
}

pub struct App {
    pub model: RefCell<Model>,
    main: RefCell<Option<MainWindow>>,
    prefs: RefCell<Option<PrefsWindow>>,
    tray: RefCell<Option<Tray>>,
    /// 0 = follow Windows, 1 = dark, 2 = light (developer flags).
    scheme: i32,
    /// Before the first pin: (pinned, fallback), for Unpin and Undo (sample path).
    before_pin: Cell<(Option<usize>, bool)>,
    /// Before the first pin: the failing test sites, restored when the pin goes (sample path).
    failing_before: RefCell<Vec<String>>,
    /// The work area's top and the main window's last placed height (physical px): as the height fits the content,
    /// the bottom edge stays where it is, after a drag too (QS10).
    main_fit: Cell<(i32, i32)>,
    /// The controller; `None` on the `--ui-state` sample path.
    pub ctl: RefCell<Option<crate::controller::Ctl>>,
    /// Set once the event loop runs; never on the `--ui-state` path.
    pub updater: OnceCell<updater::Updater>,
}

impl App {
    pub fn new(model: Model, scheme: i32) -> Rc<App> {
        let app = Rc::new(App {
            model: RefCell::new(model),
            main: RefCell::new(None),
            prefs: RefCell::new(None),
            tray: RefCell::new(None),
            scheme,
            before_pin: Cell::new((None, true)),
            failing_before: RefCell::new(Vec::new()),
            main_fit: Cell::new((0, 0)),
            ctl: RefCell::new(None),
            updater: OnceCell::new(),
        });
        app.apply_scale_factor();
        app
    }

    /// Pushes the model into every open window and the tray.
    pub fn render(&self) {
        let m = self.model.borrow();
        if let Some(ui) = self.main.borrow().as_ref() {
            ui.set_front(view::front(&m));
            ui.set_system_accent(m.system_accent);
            ui.set_prefs_open(self.prefs.borrow().is_some());
        }
        if let Some(ui) = self.prefs.borrow().as_ref() {
            view::render_prefs(ui, &m);
        }
        if let Some(tray) = self.tray.borrow().as_ref() {
            tray.set_system_accent(m.system_accent);
            let (badge, tip, action, reason) = view::tray(&m);
            tray.set_image(crate::tray::icon(tray, badge, platform::taskbar_light()));
            tray.set_tip(tip.into());
            tray.set_action(action.into());
            tray.set_reason(reason.into());
            tray.set_update(updates::ready(&m.update).into());
        }
    }

    pub fn start_tray(self: &Rc<Self>) {
        let Ok(tray) = Tray::new() else {
            log("Tray: could not create the icon");
            return;
        };
        tray.on_open(|| with(|a| a.show_main()));
        tray.on_act(|| {
            with(|a| {
                let action = if a.model.borrow().state.live() {
                    Action::Disconnect
                } else {
                    Action::Connect
                };
                a.on_action(action);
            })
        });
        tray.on_update_restart(|| with(|a| a.restart_to_update()));
        tray.on_quit(|| with(|a| a.on_action(Action::Quit)));
        *self.tray.borrow_mut() = Some(tray);
        self.render();
    }

    // -------------------------------------------------------------------------------------------------------------
    // Windows

    pub fn show_main(self: &Rc<Self>) {
        if self.main.borrow().is_none() {
            let Ok(ui) = MainWindow::new() else {
                log("Could not create the main window");
                return;
            };
            let k = self.model.borrow().ui_scale;
            let ((x, y, w, h), dpi) = platform::work_area();
            let compact = (h as f32 / dpi) < 520.0 * k + 40.0;
            ui.set_forced_scheme(self.scheme);
            ui.set_scale(k);
            ui.set_compact(compact);
            // Above the tray, 12 px from the work area's corner. The bottom edge stays there as the height fits the
            // content (QS10).
            ui.set_front(view::front(&self.model.borrow()));
            let (pw, ph) = (360.0 * dpi * k, ui.get_fit() * dpi * k);
            let gap = 12.0 * dpi;
            let ph = ph.round() as i32;
            self.main_fit.set((y, ph));
            ui.window().set_position(PhysicalPosition::new(
                x + w - (pw + gap) as i32,
                (y + h - gap as i32 - ph).max(y),
            ));
            ui.on_fit_changed(|h| {
                with(|a| {
                    a.with_main(|ui| {
                        let ph = h * ui.window().scale_factor();
                        refit(ui, &a.main_fit, ph.round() as i32);
                    })
                })
            });
            ui.on_button_pressed(|| {
                with(|a| {
                    let look = view::front(&a.model.borrow()).look;
                    match look {
                        Look::On => a.on_action(Action::Disconnect),
                        Look::Busy => a.on_action(Action::CancelConnect),
                        _ => a.on_action(Action::Connect),
                    }
                })
            });
            ui.on_action(|id| with(|a| a.on_message(id.as_str())));
            ui.on_dialog_result(|id, ok| with(|a| a.on_dialog(id.as_str(), ok)));
            ui.on_minimize(|| with(|a| a.with_main(|ui| ui.window().set_minimized(true))));
            ui.on_close_window(|| with(|a| a.close_main()));
            ui.on_drag(|| {
                with(|a| {
                    a.with_main(|ui| {
                        ui.window().with_winit_window(|w| w.drag_window());
                    })
                })
            });
            ui.window().on_close_requested(|| {
                with(|a| a.close_main());
                slint::CloseRequestResponse::HideWindow
            });
            *self.main.borrow_mut() = Some(ui);
        }
        self.render();
        self.with_main(|ui| {
            let _ = ui.show();
            ui.window().set_minimized(false);
            // The winit window exists only from a later event-loop turn: wait for it.
            let weak = ui.as_weak();
            let _ = slint::spawn_local(async move {
                let Some(ui) = weak.upgrade() else { return };
                let Ok(w) = ui.window().winit_window().await else {
                    return;
                };
                // `fit-changed` fires only on changes: the first height comes from `fit`.
                let ph = ui.get_fit() * ui.window().scale_factor();
                with(|a| refit(&ui, &a.main_fit, ph.round() as i32));
                w.focus_window();
                if let Ok(slint::winit_030::winit::raw_window_handle::RawWindowHandle::Win32(h)) =
                    slint::winit_030::winit::raw_window_handle::HasWindowHandle::window_handle(&*w).map(|h| h.as_raw())
                {
                    platform::round_corners(h.hwnd.get());
                }
            });
        });
        platform::efficiency::set_window_visible(true);
    }

    /// Opens Preferences; `tests` scrolls to the test-site tiles, and `adding` also opens the + Add tile's input.
    pub fn show_prefs(self: &Rc<Self>, tests: bool, adding: bool) {
        if self.prefs.borrow().is_none() {
            let Ok(ui) = PrefsWindow::new() else {
                log("Could not create the Preferences window");
                return;
            };
            let k = self.model.borrow().ui_scale;
            ui.set_forced_scheme(self.scheme);
            ui.set_scale(k);
            wire_prefs(&ui);
            // Filling the work area when it's under 560 px tall; else its preferred size, inside the work area.
            let ((x, y, w, h), dpi) = platform::work_area();
            let (lw, lh) = (w as f32 / (dpi * k), h as f32 / (dpi * k));
            if (h as f32 / dpi) < 560.0 {
                ui.window().set_position(PhysicalPosition::new(x, y));
                ui.window()
                    .set_size(LogicalSize::new(lw.clamp(420.0, 1000.0), lh.clamp(400.0, 900.0)));
            } else {
                ui.window()
                    .set_size(LogicalSize::new(480f32.min(lw), 640f32.min(lh - 40.0)));
            }
            ui.window().on_close_requested(|| {
                with(|a| a.close_prefs());
                slint::CloseRequestResponse::HideWindow
            });
            *self.prefs.borrow_mut() = Some(ui);
        }
        self.render();
        if let Some(ui) = self.prefs.borrow().as_ref() {
            if adding {
                ui.global::<PrefsData>().set_adding(true);
            }
            if tests || adding {
                ui.global::<PrefsData>().set_show_tests(true);
            }
            let _ = ui.show();
            ui.window().set_minimized(false);
            // The winit window is created on a later event-loop turn, so wait for it (`with_winit_window` right
            // after `show` finds none and does nothing).
            let weak = ui.as_weak();
            let _ = slint::spawn_local(async move {
                let Some(ui) = weak.upgrade() else { return };
                let Ok(w) = ui.window().winit_window().await else {
                    return;
                };
                // UI-SPEC: no maximize button. Windows draws a greyed maximize box whenever the minimize box is
                // there, so both go and only close remains. winit keeps these flags across Slint's later
                // `set_resizable` calls.
                use slint::winit_030::winit::window::WindowButtons;
                w.set_enabled_buttons(WindowButtons::CLOSE);
                // Filling a short work area: the outer frame fits it, not the inner size (else the title bar pushes
                // the bottom under the taskbar).
                let ((_, _, _, h), dpi) = platform::work_area();
                if (h as f32 / dpi) < 560.0 {
                    let (inner, outer) = (w.inner_size(), w.outer_size());
                    let frame = outer.height.saturating_sub(inner.height);
                    let _ = w.request_inner_size(slint::winit_030::winit::dpi::PhysicalSize::new(
                        inner.width,
                        (h as u32).saturating_sub(frame),
                    ));
                }
                w.focus_window();
            });
        }
        platform::efficiency::set_window_visible(true);
    }

    /// After Restart now: Preferences at General, where the result is (U3).
    pub fn show_update(self: &Rc<Self>) {
        self.show_prefs(false, false);
        if let Some(ui) = self.prefs.borrow().as_ref() {
            ui.global::<PrefsData>().set_show_version(true);
        }
    }

    fn update(&self, f: impl FnOnce(&updater::Updater)) {
        if let Some(updater) = self.updater.get() {
            f(updater);
        }
    }

    fn restart_to_update(&self) {
        self.note_restart();
        self.update(|u| u.restart());
    }

    fn with_main(&self, f: impl FnOnce(&MainWindow)) {
        if let Some(ui) = self.main.borrow().as_ref() {
            f(ui);
        }
    }

    /// The window is dropped, not hidden: detached now so nothing renders into it, freed on the next loop turn (not
    /// inside its own callback).
    fn close_main(&self) {
        let window = self.main.borrow_mut().take();
        if let Some(w) = &window {
            let _ = w.hide();
        }
        slint::Timer::single_shot(Duration::ZERO, move || drop(window));
        self.after_close();
    }

    fn close_prefs(&self) {
        let window = self.prefs.borrow_mut().take();
        if let Some(w) = &window {
            let _ = w.hide();
        }
        slint::Timer::single_shot(Duration::ZERO, move || drop(window));
        // The Preferences button no longer looks pressed.
        self.render();
        self.after_close();
    }

    fn after_close(&self) {
        if self.main.borrow().is_none() && self.prefs.borrow().is_none() {
            platform::efficiency::set_window_visible(false);
        }
    }

    // -------------------------------------------------------------------------------------------------------------
    // App scale (A20, plan Q5): SLINT_SCALE_FACTOR is read when a window is created and replaces the monitor's DPI,
    // so it is set to DPI × ui_scale, then the open windows are dropped and created again. The app never restarts.

    fn apply_scale_factor(&self) {
        let k = self.model.borrow().ui_scale;
        let ((_, _, w, h), dpi) = platform::work_area();
        if k == 1.0 {
            std::env::remove_var("SLINT_SCALE_FACTOR");
        } else {
            std::env::set_var("SLINT_SCALE_FACTOR", (dpi * k).to_string());
        }
        // A choice fits when the main window (normal or compact) fits the work area at it.
        let (lw, lh) = (w as f32 / dpi, h as f32 / dpi);
        let fits = UI_SCALES.map(|s| 360.0 * s <= lw && (520.0 * s + 40.0 <= lh || 420.0 * s <= lh));
        self.model.borrow_mut().scale_fits = fits;
    }

    fn pick_scale(&self, index: usize) {
        let Some(&k) = UI_SCALES.get(index) else { return };
        {
            let mut m = self.model.borrow_mut();
            m.scale_pending = (k != m.ui_scale).then_some(k);
        }
        self.render();
    }

    /// Apply: store `ui_scale`, then reopen whichever windows are open at the new size. The engine is untouched.
    fn apply_scale(self: &Rc<Self>) {
        let Some(k) = self.model.borrow_mut().scale_pending.take() else {
            return;
        };
        self.model.borrow_mut().ui_scale = k;
        if !self.save_ui_scale(k) {
            let path = config::config_path();
            let mut cfg = Config::load(&path);
            cfg.ui_scale = k;
            if let Err(e) = cfg.save(&path) {
                log(&format!("Size of Raasta: not saved ({e})"));
            }
        }
        let (main, prefs) = (self.main.borrow().is_some(), self.prefs.borrow().is_some());
        let (main_w, prefs_w) = (self.main.borrow_mut().take(), self.prefs.borrow_mut().take());
        if let Some(w) = &main_w {
            let _ = w.hide();
        }
        if let Some(w) = &prefs_w {
            let _ = w.hide();
        }
        let app = self.clone();
        slint::Timer::single_shot(Duration::ZERO, move || {
            drop((main_w, prefs_w));
            app.apply_scale_factor();
            if main {
                app.show_main();
            }
            if prefs {
                app.show_prefs(false, false);
            }
        });
    }

    // -------------------------------------------------------------------------------------------------------------
    // Actions

    /// A button or link in the main window: the panel's, the grey link, the dock and the search ×.
    fn on_message(self: &Rc<Self>, id: &str) {
        match id {
            "find" | "stop" => {
                let d = view::dialog(&self.model.borrow(), id);
                self.with_main(|ui| ui.set_dialog(d));
            }
            "tests" => self.show_prefs(true, false),
            "add-tests" => self.show_prefs(true, true),
            "prefs" => self.show_prefs(false, false),
            "continue" | "retry" => self.on_action(Action::StartSetup),
            "not-now" => self.on_action(Action::NotNow),
            "set-up" => self.on_action(Action::SetUp),
            "cancel-search" => self.on_action(Action::CancelSearch),
            other => log(&format!("Unknown message action {other}")),
        }
    }

    fn on_dialog(self: &Rc<Self>, id: &str, ok: bool) {
        match (id, ok) {
            ("find", true) => self.on_action(Action::FindBest),
            ("stop", true) => self.on_action(Action::StopForeign),
            _ => {}
        }
    }

    /// Closes the + Add tile's input after a site was added.
    pub fn close_add_input(&self) {
        if let Some(ui) = self.prefs.borrow().as_ref() {
            ui.global::<PrefsData>().set_adding(false);
        }
    }

    /// Empties the Sites input after a site was added (a refused one keeps its text).
    pub fn clear_site_entry(&self) {
        if let Some(ui) = self.prefs.borrow().as_ref() {
            ui.global::<PrefsData>().set_site_entry("".into());
        }
    }

    /// Every user intent goes to the controller; on the `--ui-state` path it moves the sample model instead.
    pub fn on_action(self: &Rc<Self>, action: Action) {
        log(&format!("Action: {action:?}"));
        if self.ctl.borrow().is_some() {
            self.act(action);
            return;
        }
        let mut m = self.model.borrow_mut();
        match action {
            Action::Connect | Action::StopForeign => {
                m.state = if m.none_pinned {
                    UiState::NoMethod
                } else if m.tests.is_empty() {
                    UiState::NoTestSites
                } else {
                    UiState::Connected
                };
                m.failing.clear();
            }
            Action::Disconnect | Action::CancelConnect => m.state = UiState::Off,
            Action::StartSetup => m.state = UiState::SetupQuick { tried: 3, total: 33 },
            Action::NotNow => m.state = UiState::NotSetUp,
            Action::SetUp => m.state = UiState::SetupDriver,
            // Sample path: the tiles already show a result.
            Action::CheckNow => {}
            Action::FindBest => {
                let from_on = m.state.live();
                m.find_due = false;
                m.state = UiState::Searching {
                    tested: 17,
                    total: 33,
                    minutes_left: 4,
                    from_on,
                };
            }
            Action::CancelSearch => {
                let on = matches!(m.state, UiState::Searching { from_on: true, .. });
                m.state = if on { UiState::Connected } else { UiState::Off };
            }
            Action::PickMethod(i) => {
                if m.pinned.is_none() {
                    self.before_pin.set((None, m.fallback));
                    *self.failing_before.borrow_mut() = m.failing.clone();
                } else {
                    self.before_pin.set((m.pinned, self.before_pin.get().1));
                }
                m.pinned = Some(i);
                m.none_pinned = false;
                m.pick_note = m
                    .methods
                    .get(i)
                    .is_some_and(|x| m.tests.iter().any(|t| x.fails.contains(&t.domain)));
                pinned_failing(&mut m);
            }
            Action::PickNone => {
                if m.pinned.is_none() && !m.none_pinned {
                    self.before_pin.set((None, m.fallback));
                    *self.failing_before.borrow_mut() = m.failing.clone();
                }
                m.pinned = None;
                m.none_pinned = true;
                m.pick_note = false;
                m.failing.clear();
                if m.state.live() {
                    m.state = UiState::NoMethod;
                }
            }
            Action::Unpin => {
                if m.none_pinned && m.state == UiState::NoMethod {
                    m.state = UiState::Connected;
                }
                m.none_pinned = false;
                m.pinned = None;
                m.pick_note = false;
                m.fallback = self.before_pin.get().1;
                m.failing = self.failing_before.borrow().clone();
            }
            Action::Keep => m.pick_note = false,
            Action::Undo => {
                m.pinned = self.before_pin.get().0;
                m.pick_note = false;
                if m.pinned.is_none() {
                    m.fallback = self.before_pin.get().1;
                    m.failing = self.failing_before.borrow().clone();
                } else {
                    pinned_failing(&mut m);
                }
            }
            Action::AddTestSite(input) => {
                let list: Vec<String> = m.tests.iter().map(|t| t.domain.clone()).collect();
                if let Ok(d) = check_add(&input, &list, None) {
                    m.tests.push(view::TestSite {
                        domain: d,
                        blocked: true,
                        seen: None,
                        checking: true,
                    });
                    drop(m);
                    self.close_add_input();
                    self.render();
                    return;
                }
            }
            Action::RemoveTestSite(d) => m.tests.retain(|t| t.domain != d.as_str()),
            Action::RestoreTestSites => m.tests = view::sample(UiState::Off).tests,
            Action::SetFallback(on) => m.fallback = on,
            Action::SetMode(mode) => {
                m.mode = mode;
                m.sites_note.clear();
            }
            Action::AddSite(input) => {
                let except = m.mode == Mode::AllExcept;
                let tests: Vec<String> = m.tests.iter().map(|t| t.domain.clone()).collect();
                let list = if except { &m.sites_except } else { &m.sites_only };
                match check_add(&input, list, except.then_some(&tests[..])) {
                    Ok(d) => {
                        m.sites_note.clear();
                        if except { &mut m.sites_except } else { &mut m.sites_only }.push(d);
                        self.clear_site_entry();
                    }
                    Err(AddError::IsTestSite) => {
                        m.sites_note = "This is one of your test sites. Remove it there first.".into();
                        m.sites_note_error = true;
                    }
                    Err(_) => {}
                }
            }
            Action::RemoveSite(d) => {
                m.sites_except.retain(|s| *s != d);
                m.sites_only.retain(|s| *s != d);
            }
            Action::SetStartWithWindows(on) => m.start_with_windows = on,
            Action::SetCheckMinutes(n) => m.check_minutes = n,
            Action::SetRemind(r) => {
                m.remind_days = r;
                m.find_due = r.is_some();
            }
            Action::SetSystemAccent(on) => m.system_accent = on,
            // Sample path: nothing is opened and no folder is created.
            Action::OpenConfigFolder => {}
            Action::Quit => {
                let _ = slint::quit_event_loop();
            }
        }
        drop(m);
        self.render();
    }
}

/// Sample path: a live connection on the pinned method fails exactly the test sites that
/// method can't open, so the Using row and the tiles agree with the pin note.
fn pinned_failing(m: &mut Model) {
    let Some(method) = m.pinned.and_then(|i| m.methods.get(i)) else {
        return;
    };
    if m.state.live() {
        let fails: Vec<String> = m
            .tests
            .iter()
            .filter(|t| method.fails.contains(&t.domain))
            .map(|t| t.domain.clone())
            .collect();
        m.failing = fails;
    }
}

fn wire_prefs(ui: &PrefsWindow) {
    let d = ui.global::<PrefsData>();
    let act = |action: Action| with(|a| a.on_action(action));
    d.on_find_best(|| {
        with(|a| {
            let dialog: Dialog = view::dialog(&a.model.borrow(), "find");
            if let Some(ui) = a.prefs.borrow().as_ref() {
                ui.global::<PrefsData>().set_dialog(dialog);
            }
        })
    });
    d.on_dialog_result(|id, ok| with(|a| a.on_dialog(id.as_str(), ok)));
    d.on_pick_method(move |i| {
        act(if i < 0 {
            Action::PickNone
        } else {
            Action::PickMethod(i as usize)
        })
    });
    d.on_check_now(move || act(Action::CheckNow));
    d.on_cancel_search(move || act(Action::CancelSearch));
    d.on_unpin(move || act(Action::Unpin));
    d.on_keep(move || act(Action::Keep));
    d.on_undo(move || act(Action::Undo));
    d.on_add_test_site(move |s| act(Action::AddTestSite(s.into())));
    d.on_remove_test_site(move |s| act(Action::RemoveTestSite(s.into())));
    d.on_restore_test_sites(move || act(Action::RestoreTestSites));
    d.on_set_fallback(move |on| act(Action::SetFallback(on)));
    d.on_set_mode(move |i| act(Action::SetMode(if i == 1 { Mode::Only } else { Mode::AllExcept })));
    d.on_add_site(move |s| act(Action::AddSite(s.into())));
    d.on_remove_site(move |s| act(Action::RemoveSite(s.into())));
    d.on_set_start_with_windows(move |on| act(Action::SetStartWithWindows(on)));
    d.on_set_check(move |i| {
        act(Action::SetCheckMinutes(
            CHECK_MINUTES.get(i as usize).copied().unwrap_or(60),
        ))
    });
    d.on_set_remind(move |i| {
        act(Action::SetRemind(
            REMIND_DAYS.get(i as usize).copied().unwrap_or(Some(15)),
        ))
    });
    d.on_set_system_accent(move |on| act(Action::SetSystemAccent(on)));
    d.on_pick_scale(|i| with(|a| a.pick_scale(i as usize)));
    d.on_apply_scale(|| with(|a| a.apply_scale()));
    d.on_open_config_folder(move || act(Action::OpenConfigFolder));
    d.on_set_automatic(|on| with(|a| a.update(|u| u.set_automatic(on))));
    d.on_update_check(|| with(|a| a.update(|u| u.check())));
    d.on_update_restart(|| with(|a| a.restart_to_update()));
    d.on_update_page(|| with(|a| updates::open_page(&a.model.borrow().update)));
    d.on_update_dismiss(|| with(|a| a.update(|u| u.dismiss())));
}

/// Moves the main window, wherever it is now, so its bottom edge stays put (not above the work area's top) at the new
/// height `ph`.
fn refit(ui: &MainWindow, fit: &Cell<(i32, i32)>, ph: i32) {
    let (top, last) = fit.get();
    let at = ui.window().position();
    ui.window()
        .set_position(PhysicalPosition::new(at.x, (at.y + last - ph).max(top)));
    fit.set((top, ph));
}

pub fn log(text: &str) {
    eprintln!("{text}");
}
