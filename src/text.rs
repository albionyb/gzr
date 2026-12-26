//! Small text helpers shared by the ported modules.
//!
//! Difference from gzb: Kotlin's `String.lowercase()` /
//! `equals(ignoreCase = true)` are Unicode-aware. Blood could only do
//! ASCII cheaply, so gzb lowercased ASCII bytes only. Rust std is
//! Unicode-aware, so `lower_unicode` / `eq_ci_unicode` now match
//! Kotlin for non-ASCII names too. The ASCII helpers stay for scheme
//! and host checks, where the grammar itself is ASCII.

pub fn is_alpha_b(b: u8) -> bool {
    b.is_ascii_alphabetic()
}

pub fn is_digit_b(b: u8) -> bool {
    b.is_ascii_digit()
}

pub fn lower_ascii(s: &str) -> String {
    s.to_ascii_lowercase()
}

/// Unicode lowercase, like Kotlin `String.lowercase()`.
/// Behavior change vs gzb (ASCII only); closer to Kotlin.
pub fn lower_unicode(s: &str) -> String {
    s.to_lowercase()
}

/// ASCII case-insensitive equality against an already-lowercase `want`.
pub fn eq_ci(s: &str, want: &str) -> bool {
    s.eq_ignore_ascii_case(want)
}

/// Unicode case-insensitive equality, like Kotlin
/// `equals(ignoreCase = true)`. Behavior change vs gzb for
/// non-ASCII names; closer to Kotlin.
pub fn eq_ci_unicode(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

pub fn starts_with_ci(s: &str, prefix: &str) -> bool {
    s.len() >= prefix.len()
        && s.is_char_boundary(prefix.len())
        && eq_ci(&s[..prefix.len()], prefix)
}

pub fn find_byte(s: &str, want: u8) -> Option<usize> {
    s.bytes().position(|b| b == want)
}

/// First `n` bytes, backing off to a char boundary. Kotlin's take(n)
/// counts UTF-16 chars; for the caps in Gz (labels, file names) a
/// byte cap is close enough, same as gzb.
pub fn take_bytes(s: &str, n: usize) -> String {
    if s.len() <= n {
        return s.to_string();
    }
    let mut end = n;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_helpers() {
        assert_eq!(lower_ascii("ExAmPle.COM"), "example.com");
        assert!(eq_ci("HTTPS", "https"));
        assert!(!eq_ci("httpsx", "https"));
        assert!(eq_ci_unicode("Blue", "BLUE"));
        assert!(starts_with_ci("Http://x", "http://"));
        assert_eq!(take_bytes("abcdef", 3), "abc");
        assert_eq!(take_bytes("ab", 5), "ab");
    }
}
