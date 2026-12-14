//! Typed domains: normalize what the user pastes, and the list rules (A4, A14).

/// Cut a typed site down to its domain: lowercase, no scheme, path, port or trailing dot;
/// non-ASCII labels become punycode (`xn--`). `None` when it isn't a plausible domain.
pub fn normalize(input: &str) -> Option<String> {
    let mut s = input.trim();
    if let Some(i) = s.find("://") {
        s = &s[i + 3..];
    }
    let s = s.split(['/', '?', '#']).next().unwrap_or("");
    let s = s.rsplit('@').next().unwrap_or("");
    let s = s.split(':').next().unwrap_or("");
    let s = s.trim_end_matches('.').to_lowercase();
    if s.is_empty() || s.len() > 253 || !s.contains('.') {
        return None;
    }
    let mut labels = Vec::new();
    for label in s.split('.') {
        let label = if label.is_ascii() {
            label.to_string()
        } else {
            format!("xn--{}", punycode(label)?)
        };
        let ok = !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if !ok {
            return None;
        }
        labels.push(label);
    }
    Some(labels.join("."))
}

/// The short name a tile shows: the defaults get their brand name, others show the domain.
pub fn short_name(domain: &str) -> String {
    match domain {
        "www.google.com" => "Google",
        "www.youtube.com" => "YouTube",
        "discord.com" => "Discord",
        "x.com" => "X",
        "www.wikipedia.org" => "Wikipedia",
        "archlinux.org" => "Arch Linux",
        "www.deviantart.com" => "DeviantArt",
        "proton.me" => "Proton",
        other => other,
    }
    .to_string()
}

/// Why a domain can't be added to a list, if it can't.
#[derive(Debug, PartialEq, Eq)]
pub enum AddError {
    Invalid,
    Duplicate,
    /// A test site can't go in "Leave these alone" (A14).
    IsTestSite,
}

/// Normalize `input` and check it against `list` (and, for the exclude list, the test sites).
pub fn check_add(input: &str, list: &[String], test_sites: Option<&[String]>) -> Result<String, AddError> {
    let d = normalize(input).ok_or(AddError::Invalid)?;
    if list.contains(&d) {
        return Err(AddError::Duplicate);
    }
    if test_sites.is_some_and(|t| t.contains(&d)) {
        return Err(AddError::IsTestSite);
    }
    Ok(d)
}

/// RFC 3492 punycode encoding of one label.
fn punycode(label: &str) -> Option<String> {
    const BASE: u32 = 36;
    const TMIN: u32 = 1;
    const TMAX: u32 = 26;
    fn digit(d: u32) -> char {
        (if d < 26 { b'a' + d as u8 } else { b'0' + (d - 26) as u8 }) as char
    }
    fn adapt(mut delta: u32, points: u32, first: bool) -> u32 {
        delta = if first { delta / 700 } else { delta / 2 };
        delta += delta / points;
        let mut k = 0;
        while delta > ((BASE - TMIN) * TMAX) / 2 {
            delta /= BASE - TMIN;
            k += BASE;
        }
        k + (BASE - TMIN + 1) * delta / (delta + 38)
    }
    let input: Vec<u32> = label.chars().map(|c| c as u32).collect();
    let mut out: String = label.chars().filter(|c| c.is_ascii()).collect();
    let basic = out.len() as u32;
    let mut h = basic;
    if basic > 0 {
        out.push('-');
    }
    let (mut n, mut delta, mut bias) = (128u32, 0u32, 72u32);
    while (h as usize) < input.len() {
        let m = *input.iter().filter(|&&c| c >= n).min()?;
        delta = delta.checked_add((m - n).checked_mul(h + 1)?)?;
        n = m;
        for &c in &input {
            if c < n {
                delta = delta.checked_add(1)?;
            }
            if c == n {
                let mut q = delta;
                let mut k = BASE;
                loop {
                    let t = if k <= bias {
                        TMIN
                    } else if k >= bias + TMAX {
                        TMAX
                    } else {
                        k - bias
                    };
                    if q < t {
                        break;
                    }
                    out.push(digit(t + (q - t) % (BASE - t)));
                    q = (q - t) / (BASE - t);
                    k += BASE;
                }
                out.push(digit(q));
                bias = adapt(delta, h + 1, h == basic);
                delta = 0;
                h += 1;
            }
        }
        delta += 1;
        n += 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasted_url_becomes_its_domain() {
        assert_eq!(
            normalize("https://WWW.DeviantArt.com/path:443").as_deref(),
            Some("www.deviantart.com")
        );
        assert_eq!(
            normalize("www.deviantart.com:443/x?y").as_deref(),
            Some("www.deviantart.com")
        );
        assert_eq!(normalize("  x.com. ").as_deref(), Some("x.com"));
    }

    #[test]
    fn idn_becomes_punycode() {
        assert_eq!(normalize("bücher.de").as_deref(), Some("xn--bcher-kva.de"));
        assert_eq!(normalize("пример.рф").as_deref(), Some("xn--e1afmkfd.xn--p1ai"));
    }

    #[test]
    fn invalid_is_rejected() {
        for bad in ["", "localhost", "a b.com", "-x.com", "http://", "exa_mple.com"] {
            assert_eq!(normalize(bad), None, "{bad}");
        }
    }

    #[test]
    fn every_default_test_site_has_its_short_name_else_tiles_show_raw_domains() {
        let names: Vec<String> = crate::config::DEFAULT_TEST_SITES
            .iter()
            .map(|d| short_name(d))
            .collect();
        assert_eq!(
            names,
            [
                "Google",
                "YouTube",
                "Discord",
                "X",
                "Wikipedia",
                "Arch Linux",
                "DeviantArt",
                "Proton"
            ]
        );
        assert_eq!(short_name("hbl.com"), "hbl.com");
    }

    #[test]
    fn duplicate_and_test_site_are_refused() {
        let list = vec!["hbl.com".to_string()];
        let tests = vec!["www.deviantart.com".to_string()];
        assert_eq!(check_add("HBL.com", &list, None), Err(AddError::Duplicate));
        assert_eq!(
            check_add("https://www.deviantart.com/", &list, Some(&tests)),
            Err(AddError::IsTestSite)
        );
        assert_eq!(
            check_add("www.deviantart.com", &list, None).as_deref(),
            Ok("www.deviantart.com")
        );
    }
}
