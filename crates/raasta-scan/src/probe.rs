//! The `Curl` prober and its outcome mapping (A7). Task `scan`.

use raasta_core::{Outcome, Prober};
use std::os::windows::process::CommandExt;
use std::process::Command;

const UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Probes `https://<site>/` with System32 `curl.exe`.
///
/// DNS check: only when the first probe got no TCP connection, one more probe resolves through DoH (1.1.1.1);
/// if that one gets Through at a different IP than the system resolver gave, the site is `DnsSpoofed`.
/// Blocked (connected, then cut) is DPI and costs no second probe, so ranking time doesn't double.
pub struct Curl;

impl Prober for Curl {
    fn probe(&self, site: &str) -> Outcome {
        let (first, ip) = run(site, false);
        if first != Outcome::Unreachable {
            return first;
        }
        let (doh, doh_ip) = run(site, true);
        dns_check(first, &ip, doh, &doh_ip)
    }
}

fn run(site: &str, doh: bool) -> (Outcome, String) {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let mut cmd = Command::new(format!(r"{root}\System32\curl.exe"));
    cmd.args(["-s", "-o", "NUL", "-m", "6", "-A", UA, "-w"])
        .arg("%{http_code} %{time_connect} %{time_appconnect} %{remote_ip}");
    if doh {
        cmd.args(["--doh-url", "https://1.1.1.1/dns-query"]);
    }
    match cmd
        .arg(format!("https://{site}/"))
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            (
                map(out.status.code().unwrap_or(-1), &text),
                text.split_whitespace().nth(3).unwrap_or("").into(),
            )
        }
        Err(_) => (Outcome::Unreachable, String::new()),
    }
}

/// `exit` is curl's exit code, `w` its `-w "%{http_code} %{time_connect} %{time_appconnect} ..."` output.
pub fn map(exit: i32, w: &str) -> Outcome {
    let mut f = w.split_whitespace();
    let code = f.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut secs = || f.next().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
    let (connect, tls) = (secs(), secs());
    if exit == 0 {
        Outcome::Through {
            code,
            tls_ms: (tls * 1000.0).round() as u32,
        }
    } else if connect > 0.0 {
        Outcome::Blocked { curl_exit: exit }
    } else {
        Outcome::Unreachable
    }
}

/// The first probe failed; `doh` is the same probe resolved through DoH.
pub fn dns_check(first: Outcome, system_ip: &str, doh: Outcome, doh_ip: &str) -> Outcome {
    if doh.is_through() && !doh_ip.is_empty() && doh_ip != system_ip {
        Outcome::DnsSpoofed
    } else {
        first
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_exit_0_with_200_is_through_else_open_sites_count_as_blocked() {
        assert_eq!(
            map(0, "200 0.031 0.182 1.2.3.4"),
            Outcome::Through { code: 200, tls_ms: 182 }
        );
    }

    #[test]
    fn probe_exit_0_with_403_is_through_else_deviantart_cloudfront_403_counts_as_blocked() {
        assert_eq!(
            map(0, "403 0.031 0.090 1.2.3.4"),
            Outcome::Through { code: 403, tls_ms: 90 }
        );
    }

    #[test]
    fn probe_exit_35_after_connect_is_blocked_else_dpi_resets_are_misread() {
        assert_eq!(map(35, "000 0.042 0.000 1.2.3.4"), Outcome::Blocked { curl_exit: 35 });
    }

    #[test]
    fn probe_no_connect_is_unreachable_else_no_internet_is_never_detected() {
        assert_eq!(map(28, "000 0.000000 0.000000 "), Outcome::Unreachable);
        assert_eq!(map(6, ""), Outcome::Unreachable);
    }

    #[test]
    fn probe_doh_through_at_another_ip_is_dns_spoofed_else_dns_blocking_reads_as_dpi() {
        let first = Outcome::Unreachable;
        let doh = Outcome::Through { code: 200, tls_ms: 80 };
        assert_eq!(dns_check(first, "10.0.0.1", doh, "104.244.42.1"), Outcome::DnsSpoofed);
        assert_eq!(dns_check(first, "104.244.42.1", doh, "104.244.42.1"), first);
        let blocked = Outcome::Blocked { curl_exit: 35 };
        assert_eq!(dns_check(blocked, "10.0.0.1", blocked, "104.244.42.1"), blocked);
    }
}
