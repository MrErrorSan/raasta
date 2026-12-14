#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Raasta: a tray app that runs zapret2 with the method that ranked best on your own sites.
//!
//! Flags: `--tray` starts without the window (Start with Windows); `--ui-state <name>` starts in any UI-SPEC state
//! with sample data (`view::UiState::NAMES`; for the UI audit, in every build); `--prefs` also opens Preferences;
//! `--dark` / `--light` force a theme; `--screen-at X,Y` opens on the screen holding that point (physical pixels;
//! for testing on a second screen).
slint::include_modules!();

mod app;
mod controller;
mod platform;
mod tray;
mod view;

use raasta_core::config::{self, Config};
use slint::winit_030::winit::window::{Theme, WindowAttributes};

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
            None => {
                app::log(&format!("--ui-state: one of {}", view::UiState::NAMES.join(", ")));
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
    select_backend(scheme)?;

    if ui_state.is_none() {
        // Admin-only for writing before anything is read from it; fails when not elevated (development).
        if let Err(e) = raasta_engine::secure_data_dir(&config::data_dir()) {
            app::log(&format!("Data folder not secured: {e}"));
        }
    }
    let mut model = view::sample(state);
    model.ui_scale = Config::load(&config::config_path()).ui_scale;
    let app = app::App::new(model, scheme);
    app::install(app.clone());
    if ui_state.is_none() {
        app.start_controller(has("--tray"));
    }
    if let Some(listener) = listener {
        listener.listen(|| {
            let _ = slint::invoke_from_event_loop(|| app::with(|a| a.show_main()));
        });
    }
    app.start_tray();
    if has("--tray") {
        platform::efficiency::set_window_visible(false);
    } else {
        app.show_main();
    }
    if has("--prefs") {
        app.show_prefs(false, false);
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
