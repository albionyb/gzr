//! Port of Gz AdBlock.kt (v0.0.53), via gzb: tiny domain-based
//! ad/tracker blocker. Kotlin loads assets/blocklist_base.txt and
//! the optional blocklist_extra.txt from Android assets into a
//! HashSet; here the list text is passed in.
//!
//! Difference from gzb: domains live in a std HashSet again (gzb used
//! a Vec with linear scan), and host lowercasing is Unicode-aware
//! like Kotlin (gzb was ASCII only). Matching behavior is otherwise
//! identical; this is a clean parity port, not adblock-rust.
//! Lines can be plain domains or hosts-file lines ("0.0.0.0 domain");
//! "#" starts a comment.

use std::collections::HashSet;

use crate::text::{find_byte, lower_unicode};

/// Never blocked, whatever the lists say: the game and its
/// login/payment services.
pub fn ad_allowlist() -> Vec<&'static str> {
    vec![
        "granbluefantasy.jp",
        "cygames.jp",
        "mbga.jp",
        "mobage.jp",
    ]
}

fn ad_under(host: &str, base: &str) -> bool {
    host == base || host.ends_with(&format!(".{base}"))
}

/// Parse blocklist text (one entry per line) into a deduped domain set.
pub fn ad_parse_blocklist(text: &str) -> HashSet<String> {
    let mut domains = HashSet::new();
    for raw in text.split('\n') {
        let no_comment = match find_byte(raw, b'#') {
            Some(hash) => &raw[..hash],
            None => raw,
        };
        let line = lower_unicode(no_comment.trim());
        if line.is_empty() {
            continue;
        }
        // Last whitespace-separated token (hosts-file lines).
        let mut d = line.as_str();
        for (j, b) in line.bytes().enumerate() {
            if b == b' ' || b == b'\t' {
                let rest = line[j + 1..].trim();
                if !rest.is_empty() {
                    d = rest;
                }
            }
        }
        if d.contains('.') && d != "localhost" {
            domains.insert(d.to_string());
        }
    }
    domains
}

/// True for the game's own hosts: no cosmetic hiding, no popup blocking.
pub fn ad_is_allowed(host: &str) -> bool {
    if host.is_empty() {
        return false;
    }
    let h = lower_unicode(host);
    ad_allowlist().iter().any(|base| ad_under(&h, base))
}

pub fn ad_is_blocked(host: &str, page_host: &str, domains: &HashSet<String>) -> bool {
    if host.is_empty() {
        return false;
    }
    let h = lower_unicode(host);
    // First party is never blocked.
    if !page_host.is_empty() && ad_under(&h, &lower_unicode(page_host)) {
        return false;
    }
    if ad_is_allowed(&h) {
        return false;
    }
    // Walk up parent domains: a.b.example.com -> b.example.com -> example.com
    let mut d: &str = &h;
    loop {
        if domains.contains(d) {
            return true;
        }
        match find_byte(d, b'.') {
            None => return false,
            Some(dot) => {
                d = &d[dot + 1..];
                if !d.contains('.') {
                    return false;
                }
            }
        }
    }
}

/// Hides ad containers served from the site's own domain (domain
/// blocking can't see those). Same selector list as Kotlin.
pub fn ad_hide_selectors() -> Vec<&'static str> {
    vec![
        "ins.adsbygoogle",
        "[class~='adsbygoogle']",
        "[id^='google_ads']",
        "[id^='div-gpt-ad']",
        "iframe[id^='google_ads_iframe']",
        "[id^='ad-']",
        "[id^='ads-']",
        "[id^='ad_']",
        "[id^='ads_']",
        "[class~='ad-banner']",
        "[class~='ad-container']",
        "[class~='ad-slot']",
        "[class~='ad-wrapper']",
        "[class~='ad-box']",
        "[class~='banner-ad']",
        "[class~='advert']",
        "[class~='advertisement']",
        "[class*='adsbox']",
        "[data-ad-slot]",
        "[data-ad-client]",
        "[data-google-query-id]",
        "iframe[src*='doubleclick.net']",
        "iframe[src*='googlesyndication.com']",
        "[id^='taboola']",
        "[class~='taboola']",
        "[id^='outbrain']",
        "[class*='OUTBRAIN']",
    ]
}

/// Same injected script as Kotlin cosmeticJs(). Kotlin JSON-quotes
/// the CSS; the selector list contains no double quote or backslash,
/// so plain quoting produces the identical string.
pub fn ad_cosmetic_js() -> String {
    let css = format!(
        "{}{{display:none!important}}",
        ad_hide_selectors().join(",")
    );
    format!(
        "(function(){{try{{var css=\"{css}\";function add(){{if(document.getElementById('gbf-adcss'))return;\
         var s=document.createElement('style');s.id='gbf-adcss';s.textContent=css;\
         (document.head||document.documentElement).appendChild(s);}}\
         add();setTimeout(add,1500);setTimeout(add,4000);}}catch(e){{}}}})();"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tape;

    #[test]
    fn adblock_game_hosts_are_always_allowed() {
        assert!(ad_is_allowed("game.granbluefantasy.jp"));
        assert!(ad_is_allowed("granbluefantasy.jp"));
        assert!(ad_is_allowed("static.cygames.jp"));
        assert!(!ad_is_allowed("granbluefantasy.jp.evil.example"));
        assert!(!ad_is_allowed("evilgranbluefantasy.jp"));
        assert!(!ad_is_allowed(""));
    }

    #[test]
    fn adblock_game_hosts_are_never_blocked() {
        let domains = ad_parse_blocklist("granbluefantasy.jp\nmobage.jp\n");
        assert!(!ad_is_blocked("game.granbluefantasy.jp", "example.com", &domains));
        assert!(!ad_is_blocked("connect.mobage.jp", "example.com", &domains));
    }

    #[test]
    fn adblock_first_party_is_never_blocked() {
        let domains = ad_parse_blocklist("example.com\n");
        assert!(!ad_is_blocked("cdn.example.com", "example.com", &domains));
        assert!(!ad_is_blocked("example.com", "example.com", &domains));
        assert!(!ad_is_blocked("", "example.com", &domains));
    }

    #[test]
    fn adblock_domain_and_subdomain_matching() {
        let domains = ad_parse_blocklist(
            "# comment\n0.0.0.0 ads.example.net\ntracker.example.org # inline\ndoubleclick.net\nlocalhost\nnodot\n",
        );
        assert_eq!(domains.len(), 3);
        assert!(ad_is_blocked("ads.example.net", "news.example", &domains));
        assert!(ad_is_blocked("x.ads.example.net", "news.example", &domains));
        assert!(ad_is_blocked("doubleclick.net", "news.example", &domains));
        assert!(!ad_is_blocked("example.net", "news.example", &domains));
        assert!(!ad_is_blocked("notdoubleclick.net", "news.example", &domains));
    }

    #[test]
    fn adblock_cosmetic_js_shape() {
        let js = ad_cosmetic_js();
        assert!(js.contains("gbf-adcss"));
        assert!(js.contains("ins.adsbygoogle"));
        assert!(js.contains("{display:none!important}"));
        assert_eq!(ad_hide_selectors().len(), 27);
    }

    #[test]
    fn adblock_property_allowlist_never_blocked() {
        let allow = ad_allowlist();
        for seed in 0..1000u64 {
            let mut random = Tape::new(seed);
            let base = allow[random.pick(allow.len() as u64) as usize];
            let host = format!("h{}.{}", random.pick(1000), base);
            let domains = ad_parse_blocklist(&format!("{base}\n{host}\n"));
            assert!(!ad_is_blocked(&host, "example.com", &domains), "{host}");
            assert!(ad_is_allowed(&host));
        }
    }
}
