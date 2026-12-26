//! Port of Gz UrlGate.kt (v0.0.53), via gzb: the single gate for every
//! URL that reaches WebView.loadUrl from app code.
//!
//! Allowed: https, http (upgraded to https), a bare host (https
//! added), about:blank, the built-in home marker, and file: pages
//! inside the app's own games folder. Everything else is rejected.
//!
//! Differences from Kotlin (same as gzb):
//! - games_dir is a plain path string, not java.io.File.
//! - File.canonicalPath is approximated with a prefix check plus a
//!   dot-dot segment check, so symlinks inside the games folder are
//!   not resolved. A symlink escape would pass here and fail in Kotlin.
//! - java.net.URI host parsing is approximated: authority is split by
//!   hand and the host must be letters/digits/underscore/dot/dash,
//!   which also covers the underscore hosts Chromium accepts.

use crate::text::{eq_ci, find_byte, is_alpha_b, is_digit_b};

pub const HOME_PAGE: &str = "gbf:home";

fn url_has_host(u: &str, colon: usize) -> bool {
    let bytes = u.as_bytes();
    if u.len() < colon + 3 {
        return false;
    }
    if bytes[colon + 1] != b'/' || bytes[colon + 2] != b'/' {
        return false;
    }
    let start = colon + 3;
    let mut end = start;
    while end < u.len() {
        let b = bytes[end];
        if b == b'/' || b == b'?' || b == b'#' {
            break;
        }
        end += 1;
    }
    if end == start {
        return false;
    }
    let authority = &u[start..end];
    let mut host_start = 0;
    for (i, b) in authority.bytes().enumerate() {
        if b == b'@' {
            host_start = i + 1;
        }
    }
    let mut host_end = authority.len();
    for (j, b) in authority.bytes().enumerate().skip(host_start) {
        if b == b':' {
            host_end = j;
            break;
        }
    }
    if host_end <= host_start {
        return false;
    }
    let host = &authority[host_start..host_end];
    if host.starts_with('.') || host.ends_with('.') || host.contains("..") {
        return false;
    }
    host.bytes()
        .all(|b| is_alpha_b(b) || is_digit_b(b) || b == b'_' || b == b'.' || b == b'-')
}

fn url_file_in_games(u: &str, colon: usize, games_dir: &str) -> Option<String> {
    let rest = &u[colon + 1..];
    let path = if rest.starts_with("///") {
        // Keep one leading slash: "///data/games/x" -> "/data/games/x".
        &rest[2..]
    } else if rest.starts_with("//localhost/") {
        &rest[11..]
    } else {
        return None;
    };
    if path.contains("/../") || path.ends_with("/..") {
        return None;
    }
    let prefix = format!("{games_dir}/");
    if path.starts_with(&prefix) {
        Some(u.to_string())
    } else {
        None
    }
}

/// Returns the URL that may be loaded, or None when it must be blocked.
pub fn url_sanitize(raw: &str, games_dir: &str) -> Option<String> {
    let u = raw.trim();
    if u.is_empty() {
        return None;
    }
    if u == HOME_PAGE || u == "about:blank" {
        return Some(u.to_string());
    }
    // No whitespace or control characters anywhere: they are only ever
    // used to smuggle a scheme past a prefix check ("java\tscript:").
    // Backslash too: Chromium treats it as a slash in special schemes.
    if u.bytes().any(|b| b <= 32 || b == 127 || b == b'\\') {
        return None;
    }
    // Scheme = ^[A-Za-z][A-Za-z0-9+.-]*: with no dot in it (a dot means
    // it was really a bare host like "example.com:8080/x").
    let colon = find_byte(u, b':');
    let mut scheme_ok = false;
    if let Some(c) = colon {
        if c > 0 {
            scheme_ok = is_alpha_b(u.as_bytes()[0])
                && u.as_bytes()[1..c]
                    .iter()
                    .all(|&b| is_alpha_b(b) || is_digit_b(b) || b == b'+' || b == b'-');
        }
    }
    if !scheme_ok {
        // Bare host typed into a bookmark, e.g. "gbf.wiki".
        let mut end = u.len();
        for (k, b) in u.bytes().enumerate() {
            if b == b'/' || b == b'?' || b == b'#' {
                end = k;
                break;
            }
        }
        let host = &u[..end];
        if host.contains('.') {
            return Some(format!("https://{u}"));
        }
        return None;
    }
    let c = colon.unwrap();
    let scheme = &u[..c];
    if eq_ci(scheme, "https") || eq_ci(scheme, "http") {
        if url_has_host(u, c) {
            return Some(format!("https{}", &u[c..]));
        }
        return None;
    }
    if eq_ci(scheme, "file") {
        return url_file_in_games(u, c, games_dir);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tape;

    #[test]
    fn urlgate_https_passes() {
        assert_eq!(
            url_sanitize("https://game.granbluefantasy.jp/", "/g").as_deref(),
            Some("https://game.granbluefantasy.jp/")
        );
    }

    #[test]
    fn urlgate_http_is_upgraded() {
        assert_eq!(
            url_sanitize("http://example.com/x", "/g").as_deref(),
            Some("https://example.com/x")
        );
    }

    #[test]
    fn urlgate_bare_host_gets_https() {
        assert_eq!(
            url_sanitize("gbf.wiki/", "/g").as_deref(),
            Some("https://gbf.wiki/")
        );
        assert_eq!(
            url_sanitize("example.com:8080/x", "/g").as_deref(),
            Some("https://example.com:8080/x")
        );
    }

    #[test]
    fn urlgate_dangerous_schemes_are_blocked() {
        let bad = [
            "javascript:alert(1)",
            "JaVaScRiPt:alert(1)",
            "data:text/html,<script>alert(1)</script>",
            "intent://example.com#Intent;scheme=https;end",
            "content://com.example.provider/secret",
            "market://details?id=com.example",
            "tool:settings",
            "java\tscript:alert(1)",
            " https://example.com\" onclick=\"x",
            "",
            "not a url",
        ];
        for b in bad {
            assert!(url_sanitize(b, "/g").is_none(), "{b}");
        }
    }

    #[test]
    fn urlgate_file_outside_games_is_blocked() {
        assert!(url_sanitize(
            "file:///data/data/com.gzbrowser/shared_prefs/gbf.xml",
            "/data/games"
        )
        .is_none());
        assert!(url_sanitize("file:///sdcard/Download/evil.html", "/data/games").is_none());
        assert!(url_sanitize("file:///data/games/../secret.html", "/data/games").is_none());
        assert!(url_sanitize("file://evil.example/data/games/x.html", "/data/games").is_none());
    }

    #[test]
    fn urlgate_file_inside_games_passes() {
        assert_eq!(
            url_sanitize("file:///data/games/game.html", "/data/games").as_deref(),
            Some("file:///data/games/game.html")
        );
    }

    #[test]
    fn urlgate_underscore_host_passes_backslash_blocked() {
        assert_eq!(
            url_sanitize("https://my_host.example/x", "/g").as_deref(),
            Some("https://my_host.example/x")
        );
        assert_eq!(
            url_sanitize("HTTPS://EXAMPLE.com/x", "/g").as_deref(),
            Some("https://EXAMPLE.com/x")
        );
        assert!(url_sanitize("https://example.com\\@evil.example/", "/g").is_none());
        assert!(url_sanitize("javascript:alert(1)", "/g").is_none());
    }

    #[test]
    fn urlgate_home_marker_and_blank_pass() {
        assert_eq!(url_sanitize("gbf:home", "/g").as_deref(), Some("gbf:home"));
        assert_eq!(
            url_sanitize("about:blank", "/g").as_deref(),
            Some("about:blank")
        );
        assert!(url_sanitize("about:config", "/g").is_none());
    }

    #[test]
    fn urlgate_property_output_is_never_a_dangerous_scheme() {
        for seed in 0..1000u64 {
            let mut random = Tape::new(seed);
            let n = random.pick(40);
            let buf: Vec<u8> = (0..n)
                .map(|_| (32 + random.pick(95)) as u8)
                .collect();
            let input = String::from_utf8_lossy(&buf);
            if let Some(v) = url_sanitize(&input, "/data/games") {
                assert!(
                    v.starts_with("https://")
                        || v == "gbf:home"
                        || v == "about:blank"
                        || v.starts_with("file:///data/games/"),
                    "seed {seed}: {v}"
                );
            }
        }
    }

    #[test]
    fn urlgate_property_known_bad_schemes_never_pass() {
        let schemes = [
            "javascript", "data", "intent", "content", "market", "blob",
            "vbscript", "about", "chrome", "view-source",
        ];
        for seed in 0..1000u64 {
            let mut random = Tape::new(seed);
            let scheme = schemes[random.pick(schemes.len() as u64) as usize];
            let tail = random.pick(100000);
            let input = format!("{scheme}:x{tail}");
            assert!(url_sanitize(&input, "/data/games").is_none(), "{input}");
        }
    }
}
