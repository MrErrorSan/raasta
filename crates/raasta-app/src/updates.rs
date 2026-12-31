//! Joins the updater to Raasta: its names, keys and folders, and what Preferences and the tray show (UI-SPEC "Updates").

use raasta_core::config;
use updater::{Banner, Check, Config, View};

const REPO: &str = "MrErrorSan/raasta";
const NOW: &str = env!("CARGO_PKG_VERSION");
const NO_ANSWER: &str = "Couldn't check for updates on GitHub.";

/// `secured`: only administrators can write to the data folder. Otherwise nothing is downloaded or installed.
pub fn config(secured: bool) -> Config {
    let keys = option_env!("RAASTA_TEST_KEY").unwrap_or(include_str!("../update-keys.txt"));
    let keys = keys.lines().map(str::trim);
    Config {
        app: "Raasta",
        repo: REPO,
        // The AppId in packaging/windows/Raasta.iss.
        app_id: "{8C78D53E-53E3-4D83-AEE2-19BC211A9836}",
        version: NOW,
        keys: keys
            .filter(|l| secured && !l.is_empty() && !l.starts_with('#'))
            .collect(),
        state: config::data_dir().join("updates.json"),
        downloads: config::data_dir().join("update"),
        may_install: || true,
        // Set only when building for a test on this PC; scripts/release.ps1 refuses such a build.
        test_feed: option_env!("RAASTA_TEST_FEED"),
    }
}

/// The button and its panel, and the line under the version.
#[derive(Debug, Default, PartialEq)]
pub struct News {
    /// 0 none, 1 ready, 2 updated, 3 failed.
    pub kind: i32,
    pub title: String,
    pub message: String,
    pub row: String,
}

pub fn news(view: &View) -> News {
    let unchecked = view.check == Check::Failed;
    let (kind, title, message, row) = match &view.banner {
        Banner::None => (0, String::new(), String::new(), String::new()),
        Banner::Ready(v) => (
            1,
            format!("Raasta {v} is ready"),
            "It will be installed the next time Raasta starts.".into(),
            format!("{v} is ready to install."),
        ),
        Banner::Updated(v) => (2, format!("Raasta was updated to {v}"), String::new(), String::new()),
        Banner::Failed(v) => (
            3,
            format!("Raasta {v} didn't install"),
            if unchecked {
                NO_ANSWER.into()
            } else {
                format!("You still have Raasta {NOW}.")
            },
            format!("The update to {v} didn't install."),
        ),
    };
    News {
        kind: if view.dismissed { 0 } else { kind },
        title,
        message,
        row: match view.check {
            _ if !view.installed => "This copy doesn't update itself.".into(),
            Check::Idle => row,
            Check::Checking => "Checking for updates…".into(),
            Check::UpToDate => "You have the latest version.".into(),
            Check::Failed => NO_ANSWER.into(),
        },
    }
}

/// The version that waits for a restart, for the tray menu; "" for none.
pub fn ready(view: &View) -> &str {
    match &view.banner {
        Banner::Ready(v) => v,
        _ => "",
    }
}

/// The page of the version the panel is about, in the browser. Through Explorer, which opens it as the signed-in user
/// and without Raasta's administrator rights.
pub fn open_page(view: &View) {
    let page = match &view.banner {
        Banner::Ready(v) | Banner::Updated(v) | Banner::Failed(v) => format!("tag/v{v}"),
        Banner::None => "latest".into(),
    };
    let _ = std::process::Command::new("explorer.exe")
        .arg(format!("https://github.com/{REPO}/releases/{page}"))
        .spawn();
}

/// The `--ui-state` names of the three pieces of news, shown over Off.
pub const SAMPLES: [&str; 3] = ["update-ready", "update-done", "update-failed"];

pub fn sample(name: &str) -> Option<View> {
    let banner = match name {
        "update-ready" => Banner::Ready("0.0.3".into()),
        "update-done" => Banner::Updated(NOW.into()),
        "update-failed" => Banner::Failed("0.0.3".into()),
        "" => Banner::None,
        _ => return None,
    };
    Some(View {
        banner,
        automatic: true,
        installed: true,
        ..View::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// If this breaks, a failed update looks like a success, or the panel can't be closed.
    #[test]
    fn the_news_says_what_happened_until_it_is_closed() {
        let news_of = |name: &str| news(&sample(name).unwrap());
        assert_eq!(news_of("").kind, 0);
        assert_eq!(news_of("update-ready").title, "Raasta 0.0.3 is ready");
        let done = news_of("update-done");
        assert_eq!((done.kind, done.title), (2, format!("Raasta was updated to {NOW}")));
        let failed = news_of("update-failed");
        assert_eq!(
            (failed.kind, failed.message),
            (3, format!("You still have Raasta {NOW}."))
        );
        let mut view = sample("update-ready").unwrap();
        view.dismissed = true;
        assert_eq!((news(&view).kind, ready(&view)), (0, "0.0.3"));
    }
}
