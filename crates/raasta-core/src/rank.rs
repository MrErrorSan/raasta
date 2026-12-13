//! The pass rule and the rank key, pure (A7). Task `scan`.

use crate::{Outcome, RankResult};
use std::cmp::Ordering;

/// One strategy's result from its probes, every round flattened: `(site, outcome)`.
pub fn result(id: &str, ranked_at: &str, probes: &[(String, Outcome)]) -> RankResult {
    let mut failed_sites: Vec<String> = Vec::new();
    let mut tls: Vec<u32> = Vec::new();
    for (site, o) in probes {
        match o {
            Outcome::Through { tls_ms, .. } => tls.push(*tls_ms),
            _ if !failed_sites.contains(site) => failed_sites.push(site.clone()),
            _ => {}
        }
    }
    tls.sort_unstable();
    let n = tls.len();
    let median_tls_ms = match n {
        0 => 0,
        _ if n % 2 == 1 => tls[n / 2],
        _ => (tls[n / 2 - 1] + tls[n / 2]) / 2,
    };
    RankResult {
        id: id.to_string(),
        ranked_at: ranked_at.to_string(),
        through: n as u32,
        total: probes.len() as u32,
        pass: !probes.is_empty() && failed_sites.is_empty(),
        failed_sites,
        median_tls_ms,
        valid: true,
    }
}

/// The engine exited early: never probed, sorted last, never chosen.
pub fn invalid(id: &str, ranked_at: &str) -> RankResult {
    RankResult {
        id: id.to_string(),
        ranked_at: ranked_at.to_string(),
        through: 0,
        total: 0,
        failed_sites: Vec::new(),
        median_tls_ms: 0,
        pass: false,
        valid: false,
    }
}

/// Sort by the rank key: `(pass desc, through/total desc, median_tls_ms asc, catalogue index asc)`, invalid last.
pub fn sort(results: &mut [RankResult], catalogue: &[String]) {
    let index = |id: &str| catalogue.iter().position(|c| c == id).unwrap_or(usize::MAX);
    results.sort_by(|a, b| {
        b.valid
            .cmp(&a.valid)
            .then(b.pass.cmp(&a.pass))
            .then_with(|| share(b, a))
            .then(a.median_tls_ms.cmp(&b.median_tls_ms))
            .then_with(|| index(&a.id).cmp(&index(&b.id)))
    });
}

fn share(a: &RankResult, b: &RankResult) -> Ordering {
    let (at, bt) = (a.total.max(1) as u64, b.total.max(1) as u64);
    (a.through as u64 * bt).cmp(&(b.through as u64 * at))
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: Outcome = Outcome::Through { code: 200, tls_ms: 100 };
    const B: Outcome = Outcome::Blocked { curl_exit: 35 };

    fn probes(list: &[(&str, Outcome)]) -> Vec<(String, Outcome)> {
        list.iter().map(|(s, o)| (s.to_string(), *o)).collect()
    }

    #[test]
    fn rank_pass_needs_every_site_every_round_else_a_method_breaking_open_sites_wins() {
        // google.com opened without Raasta; the strategy breaks it in round 2.
        let r = result(
            "s",
            "2026-12-13",
            &probes(&[("x.com", T), ("google.com", T), ("x.com", T), ("google.com", B)]),
        );
        assert!(!r.pass);
        assert_eq!((r.through, r.total), (3, 4));
        assert_eq!(r.failed_sites, vec!["google.com".to_string()]);
        let ok = result(
            "s",
            "d",
            &probes(&[("x.com", T), ("google.com", T), ("x.com", T), ("google.com", T)]),
        );
        assert!(ok.pass && ok.valid);
    }

    #[test]
    fn rank_median_tls_is_over_through_probes_only_else_fast_failures_look_fast() {
        let t = |ms| Outcome::Through { code: 403, tls_ms: ms };
        let r = result(
            "s",
            "d",
            &probes(&[("a", t(100)), ("a", t(300)), ("b", B), ("b", Outcome::Unreachable)]),
        );
        assert_eq!(r.median_tls_ms, 200);
    }

    #[test]
    fn rank_order_follows_the_key_with_invalid_last_else_a_worse_method_is_chosen() {
        let mk = |id: &str, pass, through, median, valid| RankResult {
            id: id.into(),
            ranked_at: "d".into(),
            through,
            total: 4,
            failed_sites: vec![],
            median_tls_ms: median,
            pass,
            valid,
        };
        let catalogue: Vec<String> = ["a", "b", "c", "d", "e", "f"].iter().map(|s| s.to_string()).collect();
        let mut rs = vec![
            mk("a", false, 0, 0, false),
            mk("b", false, 2, 50, true),
            mk("c", false, 3, 900, true),
            mk("d", true, 4, 300, true),
            mk("e", true, 4, 200, true),
            mk("f", true, 4, 200, true),
        ];
        sort(&mut rs, &catalogue);
        let ids: Vec<&str> = rs.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["e", "f", "d", "c", "b", "a"]);
    }
}
