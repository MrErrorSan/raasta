//! Write the one site file the mode needs, and give the argument that reads it (A14).

use raasta_core::config::{Config, Mode};
use raasta_core::state::Baseline;
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

pub const ONLY_FILE: &str = "list-general-user.txt";
pub const EXCEPT_FILE: &str = "list-exclude-user.txt";

/// The domains "Only these sites" runs on: the user's list plus every test site whose last baseline was Blocked.
pub fn only_list(cfg: &Config, baseline: &BTreeMap<String, Baseline>) -> Vec<String> {
    let mut list = cfg.sites_only.clone();
    for t in &cfg.test_sites {
        if baseline.get(t) == Some(&Baseline::Blocked) && !list.contains(t) {
            list.push(t.clone());
        }
    }
    list
}

/// Writes `lists_dir\<file>` for the mode, one domain per line, atomically, and returns the site-filter argument.
/// `None` in "All sites except these" with nothing listed: no filter, the trick runs on all port 80/443 traffic.
pub fn write(lists_dir: &Path, cfg: &Config, baseline: &BTreeMap<String, Baseline>) -> io::Result<Option<String>> {
    let (file, flag, list) = match cfg.mode {
        Mode::Only => (ONLY_FILE, "--hostlist", only_list(cfg, baseline)),
        Mode::AllExcept => (EXCEPT_FILE, "--hostlist-exclude", cfg.sites_except.clone()),
    };
    if cfg.mode == Mode::AllExcept && list.is_empty() {
        return Ok(None);
    }
    let path = lists_dir.join(file);
    let mut text = list.join("\n");
    text.push('\n');
    raasta_core::write_atomic(&path, text.as_bytes())?;
    Ok(Some(format!("{flag}={}", path.display())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use raasta_core::domains::{check_add, AddError};

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("raasta-sites-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn baseline() -> BTreeMap<String, Baseline> {
        BTreeMap::from([
            ("www.deviantart.com".into(), Baseline::Blocked),
            ("x.com".into(), Baseline::Blocked),
            ("www.youtube.com".into(), Baseline::Open),
        ])
    }

    #[test]
    fn only_writes_sites_plus_blocked_test_sites_else_a_blocked_test_site_never_opens() {
        let d = dir("only");
        let cfg = Config {
            mode: Mode::Only,
            sites_only: vec!["nadra.gov.pk".into(), "x.com".into()],
            ..Config::default()
        };
        let arg = write(&d, &cfg, &baseline()).unwrap().unwrap();
        assert_eq!(arg, format!("--hostlist={}", d.join(ONLY_FILE).display()));
        let text = std::fs::read_to_string(d.join(ONLY_FILE)).unwrap();
        assert_eq!(text, "nadra.gov.pk\nx.com\nwww.deviantart.com\n");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn all_except_writes_its_own_list_to_the_exclude_file_else_a_left_alone_bank_gets_the_trick() {
        let d = dir("except");
        let cfg = Config {
            sites_except: vec!["hbl.com".into()],
            sites_only: vec!["nadra.gov.pk".into()],
            ..Config::default()
        };
        let arg = write(&d, &cfg, &baseline()).unwrap().unwrap();
        assert_eq!(arg, format!("--hostlist-exclude={}", d.join(EXCEPT_FILE).display()));
        assert_eq!(std::fs::read_to_string(d.join(EXCEPT_FILE)).unwrap(), "hbl.com\n");
        assert!(!d.join(ONLY_FILE).exists());
        let empty = Config::default();
        assert_eq!(write(&d, &empty, &baseline()).unwrap(), None);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn test_site_is_refused_in_all_except_else_raasta_would_leave_its_own_check_site_alone() {
        let cfg = Config::default();
        assert_eq!(
            check_add("https://x.com/", &cfg.sites_except, Some(&cfg.test_sites)),
            Err(AddError::IsTestSite)
        );
    }
}
