//! Whether a site opens from its probes, and why not (D-j, D-m). Shared by ranking, health checks and the tiles.

use crate::Outcome;

/// One site's result over its probes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// At least 2 of 3 got through: the last probe's HTTP code (5xx included) and the median TLS time.
    Opens { code: u16, tls_ms: u32 },
    /// Mostly `Blocked`: TCP connected, then the connection was cut.
    Cut,
    /// Mostly `DnsSpoofed`: the provider gives a false address.
    DnsBlock,
    /// Mostly `Unreachable` while another site connects (so not No internet).
    NoConnection,
    /// Doesn't open, with no reason seen in 2 of 3 probes.
    Fails,
}

impl Verdict {
    pub fn opens(&self) -> bool {
        matches!(self, Verdict::Opens { .. })
    }
}

/// A site opens when at least 2 of 3 probes get through (1 of 1 for a single baseline probe).
pub fn opens(outcomes: &[Outcome]) -> bool {
    let through = outcomes.iter().filter(|o| o.is_through()).count();
    !outcomes.is_empty() && through * 3 >= outcomes.len() * 2
}

/// One verdict per site, in first-seen order.
pub fn verdicts(probes: &[(String, Outcome)]) -> Vec<(String, Verdict)> {
    let mut sites: Vec<&str> = Vec::new();
    for (s, _) in probes {
        if !sites.contains(&s.as_str()) {
            sites.push(s);
        }
    }
    sites
        .into_iter()
        .map(|site| {
            let os: Vec<Outcome> = probes.iter().filter(|(s, _)| s == site).map(|(_, o)| *o).collect();
            let others_connect = probes.iter().any(|(s, o)| s != site && *o != Outcome::Unreachable);
            (site.to_string(), verdict(&os, others_connect))
        })
        .collect()
}

fn verdict(os: &[Outcome], others_connect: bool) -> Verdict {
    if opens(os) {
        let mut tls = Vec::new();
        let mut code = 0;
        for o in os {
            if let Outcome::Through { code: c, tls_ms } = o {
                code = *c;
                tls.push(*tls_ms);
            }
        }
        return Verdict::Opens {
            code,
            tls_ms: median(&mut tls),
        };
    }
    let most = |f: fn(&Outcome) -> bool| os.iter().filter(|o| f(o)).count() * 3 >= os.len() * 2;
    if most(|o| matches!(o, Outcome::Blocked { .. })) {
        Verdict::Cut
    } else if most(|o| *o == Outcome::DnsSpoofed) {
        Verdict::DnsBlock
    } else if others_connect && most(|o| *o == Outcome::Unreachable) {
        Verdict::NoConnection
    } else {
        Verdict::Fails
    }
}

/// Median of `v` (sorted in place); 0 when empty.
pub(crate) fn median(v: &mut [u32]) -> u32 {
    v.sort_unstable();
    let n = v.len();
    match n {
        0 => 0,
        _ if n % 2 == 1 => v[n / 2],
        _ => (v[n / 2 - 1] + v[n / 2]) / 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: Outcome = Outcome::Through { code: 200, tls_ms: 100 };
    const B: Outcome = Outcome::Blocked { curl_exit: 35 };
    const D: Outcome = Outcome::DnsSpoofed;
    const U: Outcome = Outcome::Unreachable;

    fn probes(list: &[(&str, Outcome)]) -> Vec<(String, Outcome)> {
        list.iter().map(|(s, o)| (s.to_string(), *o)).collect()
    }

    fn of<'a>(v: &'a [(String, Verdict)], site: &str) -> &'a Verdict {
        &v.iter().find(|(s, _)| s == site).unwrap().1
    }

    #[test]
    fn opens_needs_2_of_3_and_takes_1_of_1_else_flaky_probes_switch_methods_or_the_baseline_never_opens() {
        assert!(opens(&[T, B, T]));
        assert!(!opens(&[B, T, B]));
        assert!(opens(&[T]));
        assert!(!opens(&[]));
    }

    #[test]
    fn verdict_reasons_need_2_of_3_and_no_internet_is_not_a_site_reason_else_tiles_blame_the_wrong_thing() {
        let s503 = Outcome::Through { code: 503, tls_ms: 90 };
        let v = verdicts(&probes(&[
            ("dns", D),
            ("dns", D),
            ("dns", T),
            ("addr", U),
            ("addr", T),
            ("addr", U),
            ("cut", B),
            ("cut", B),
            ("cut", B),
            ("mixed", B),
            ("mixed", D),
            ("mixed", U),
            ("down", s503),
            ("down", B),
            ("down", s503),
        ]));
        let order: Vec<&str> = v.iter().map(|(s, _)| s.as_str()).collect();
        assert_eq!(order, ["dns", "addr", "cut", "mixed", "down"]);
        assert_eq!(*of(&v, "dns"), Verdict::DnsBlock);
        assert_eq!(*of(&v, "addr"), Verdict::NoConnection);
        assert_eq!(*of(&v, "cut"), Verdict::Cut);
        assert_eq!(*of(&v, "mixed"), Verdict::Fails);
        assert_eq!(*of(&v, "down"), Verdict::Opens { code: 503, tls_ms: 90 });
        assert!(v.iter().filter(|(_, v)| v.opens()).count() == 1);

        // Every probe Unreachable is No internet: no site gets "No connection".
        let all = verdicts(&probes(&[("a", U), ("a", U), ("b", U), ("b", U)]));
        assert!(all.iter().all(|(_, v)| *v == Verdict::Fails));
    }
}
