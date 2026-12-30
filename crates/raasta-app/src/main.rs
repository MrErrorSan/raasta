#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Raasta: a tray app that runs zapret2 with the method that ranked best on your own sites.
//!
//! Flags: `--tray` starts without the window (Start with Windows); `--ui-state <name>` starts in any UI-SPEC state
//! with sample data (`view::UiState::NAMES`, `updates::SAMPLES`; for the UI audit, in every build); `--prefs` also
//! opens Preferences;
//! `--dark` / `--light` force a theme; `--screen-at X,Y` opens on the screen holding that point (physical pixels;
//! for testing on a second screen). The setup of an update adds `--updated` or `--update-failed`.
slint::include_modules!();

mod app;
mod controller;
mod platform;
mod tray;
mod updates;
mod view;

use raasta_core::config::{self, Config};
use slint::winit_030::winit::window::{Theme, WindowAttributes};
use std::time::Duration;

fn main() -> Result<(), slint::PlatformError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    let scheme = if has("--dark") {
        1
    } else if has("--light") {
        2
    } else {
        0
    };
    let ui_state = args
        .iter()
        .position(|a| a == "--ui-state")
        .and_then(|i| args.get(i + 1));
    let state = match ui_state {
        Some(name) => match view::UiState::from_name(name) {
            Some(s) => s,
            None if updates::SAMPLES.contains(&name.as_str()) => view::UiState::Off,
            None => {
                let names = [&view::UiState::NAMES[..], &updates::SAMPLES[..]].concat();
                app::log(&format!("--ui-state: one of {}", names.join(", ")));
                std::process::exit(2);
            }
        },
        None => view::UiState::Off,
    };

    platform::dpi_aware();
    let screen_at = args
        .iter()
        .position(|a| a == "--screen-at")
        .and_then(|i| args.get(i + 1));
    if let Some((x, y)) = screen_at.and_then(|s| s.split_once(',')) {
        if let (Ok(x), Ok(y)) = (x.trim().parse(), y.trim().parse()) {
            let _ = platform::SCREEN_AT.set((x, y));
        }
    }
    // `--ui-state` is a preview harness: it never joins the single instance, so it can run
    // next to a real (possibly elevated) Raasta without forwarding to it.
    let listener = if ui_state.is_some() {
        None
    } else {
        match platform::instance::start() {
            platform::instance::Start::Forwarded => return Ok(()),
            platform::instance::Start::Primary(l) => Some(l),
        }
    };
    let started = if ui_state.is_none() {
        // Admin-only for writing before anything is read from it; fails when not elevated (development).
        let secured = raasta_engine::secure_data_dir(&config::data_dir())
            .map_err(|e| app::log(&format!("Data folder not secured: {e}")))
            .is_ok();
        // Before the engine or a window: the setup replaces this copy and starts the new one.
        match updater::start(updates::config(secured), !has("--tray")) {
            Some(started) => Some(started),
            None => return Ok(()),
        }
    } else {
        None
    };
    select_backend(scheme)?;

    let mut model = view::sample(state);
    // Where the news is: after Restart now, and in its previews.
    let mut show_update = false;
    if let Some(update) = ui_state.and_then(|name| updates::sample(name)) {
        model.update = update;
        show_update = true;
    }
    model.ui_scale = Config::load(&config::config_path()).ui_scale;
    let app = app::App::new(model, scheme);
    app::install(app.clone());
    let mut in_tray = has("--tray");
    if let Some(started) = &started {
        app.model.borrow_mut().update = started.view().clone();
        // The setup always starts Raasta with --tray; the updater knows how the user had started it.
        in_tray = !started.open_window;
        show_update = app.start_controller(in_tray, has("--updated") || has("--update-failed"));
    }
    if let Some(listener) = listener {
        listener.listen(|| {
            let _ = slint::invoke_from_event_loop(|| app::with(|a| a.show_main()));
        });
    }
    app.start_tray();
    if in_tray {
        platform::efficiency::set_window_visible(false);
    } else {
        app.show_main();
    }
    if has("--prefs") {
        app.show_prefs(false, false);
    }
    if show_update {
        app.show_update();
    }
    if let Some(started) = started {
        // From the running event loop: only then does this version count as started.
        slint::Timer::single_shot(Duration::ZERO, move || {
            let updater = started.run(|view| {
                let _ = slint::invoke_from_event_loop(move || {
                    app::with(|a| {
                        a.model.borrow_mut().update = view;
                        a.render();
                    })
                });
            });
            app::with(|a| {
                let _ = a.updater.set(updater);
            });
        });
    }
    drop(app);

    slint::run_event_loop_until_quit()?;
    app::uninstall();
    Ok(())
}

/// The forced theme (developer flags) for every window.
fn select_backend(scheme: i32) -> Result<(), slint::PlatformError> {
    let theme = match scheme {
        1 => Some(Theme::Dark),
        2 => Some(Theme::Light),
        _ => None,
    };
    slint::BackendSelector::new()
        .with_winit_window_attributes_hook(move |attrs: WindowAttributes| {
            if theme.is_some() {
                attrs.with_theme(theme)
            } else {
                attrs
            }
        })
        .select()
}
