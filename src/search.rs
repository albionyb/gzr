//! Port of Gz SearchEngines.kt (v0.0.53) plus the address-bar
//! decision from MainActivity.load(), via gzb. Engine names are
//! proper nouns and stay as-is in every UI language; Chinese engines
//! keep their hanzi name beside the romanized one. Templates carry
//! one %s placeholder.

use crate::text::{find_byte, is_alpha_b, is_digit_b, lower_ascii, starts_with_ci};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchEngine {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub template: &'static str,
}

pub const SEARCH_DEFAULT_ID: &str = "duckduckgo";

pub fn search_engines() -> Vec<SearchEngine> {
    vec![
        // Global
        SearchEngine { id: "google", name: "Google", group: "Global", template: "https://www.google.com/search?q=%s" },
        SearchEngine { id: "bing", name: "Bing", group: "Global", template: "https://www.bing.com/search?q=%s" },
        SearchEngine { id: "duckduckgo", name: "DuckDuckGo", group: "Global", template: "https://duckduckgo.com/?q=%s" },
        SearchEngine { id: "brave", name: "Brave", group: "Global", template: "https://search.brave.com/search?q=%s" },
        SearchEngine { id: "yahoo", name: "Yahoo", group: "Global", template: "https://search.yahoo.com/search?p=%s" },
        SearchEngine { id: "yandex", name: "Yandex", group: "Global", template: "https://yandex.com/search/?text=%s" },
        SearchEngine { id: "ecosia", name: "Ecosia", group: "Global", template: "https://www.ecosia.org/search?q=%s" },
        SearchEngine { id: "startpage", name: "Startpage", group: "Global", template: "https://www.startpage.com/sp/search?query=%s" },
        SearchEngine { id: "mojeek", name: "Mojeek", group: "Global", template: "https://www.mojeek.com/search?q=%s" },
        // China
        SearchEngine { id: "baidu", name: "Baidu 百度", group: "China", template: "https://www.baidu.com/s?wd=%s" },
        SearchEngine { id: "sogou", name: "Sogou 搜狗", group: "China", template: "https://www.sogou.com/web?query=%s" },
        SearchEngine { id: "so360", name: "360搜索", group: "China", template: "https://www.so.com/s?q=%s" },
        SearchEngine { id: "shenma", name: "Shenma 神马搜索", group: "China", template: "https://m.sm.cn/s?q=%s" },
        SearchEngine { id: "bingcn", name: "Bing China 必应", group: "China", template: "https://cn.bing.com/search?q=%s" },
        // Japan and Korea
        SearchEngine { id: "yahoojp", name: "Yahoo! Japan", group: "Japan & Korea", template: "https://search.yahoo.co.jp/search?p=%s" },
        SearchEngine { id: "naver", name: "Naver", group: "Japan & Korea", template: "https://search.naver.com/search.naver?query=%s" },
    ]
}

pub fn search_by_id(id: &str) -> SearchEngine {
    let all = search_engines();
    if let Some(e) = all.iter().find(|e| e.id == id) {
        return e.clone();
    }
    // Kotlin: unknown or null id falls back to the default engine.
    all.iter()
        .find(|e| e.id == SEARCH_DEFAULT_ID)
        .unwrap_or(&all[0])
        .clone()
}

/// java.net.URLEncoder.encode(query, "UTF-8"): letters, digits and
/// ".", "-", "*", "_" pass through, space becomes "+", every other
/// UTF-8 byte becomes %XX with uppercase hex.
pub fn url_encode_form(query: &str) -> String {
    let hex = b"0123456789ABCDEF";
    let mut out = Vec::with_capacity(query.len());
    for &b in query.as_bytes() {
        if is_alpha_b(b) || is_digit_b(b) || b == b'.' || b == b'-' || b == b'*' || b == b'_' {
            out.push(b);
        } else if b == b' ' {
            out.push(b'+');
        } else {
            out.push(b'%');
            out.push(hex[(b / 16) as usize]);
            out.push(hex[(b % 16) as usize]);
        }
    }
    String::from_utf8(out).expect("form encoding is ASCII")
}

pub fn search_url(id: &str, query: &str) -> String {
    search_by_id(id)
        .template
        .replacen("%s", &url_encode_form(query), 1)
}

/// Port of the decision inside MainActivity.load(): what the address
/// bar does with typed input. None means "do nothing" (empty input,
/// or an explicit non-web scheme, which Gz answers with a blocked
/// toast). Note this is the address bar only; programmatic loads go
/// through url_sanitize instead.
pub fn address_resolve(input: &str, engine_id: &str) -> Option<String> {
    let q = input.trim();
    if q.is_empty() {
        return None;
    }
    // An explicit non-web scheme (file:, javascript:, data:, intent:...)
    // is never a search query and never loads from the address bar.
    // Kotlin regex: ^([A-Za-z][A-Za-z0-9+-]*):
    let colon = find_byte(q, b':');
    let mut scheme = String::new();
    if let Some(c) = colon {
        if c > 0
            && is_alpha_b(q.as_bytes()[0])
            && q.as_bytes()[1..c]
                .iter()
                .all(|&b| is_alpha_b(b) || is_digit_b(b) || b == b'+' || b == b'-')
        {
            scheme = lower_ascii(&q[..c]);
        }
    }
    let looks_like_host_port = match colon {
        Some(c) if c + 1 < q.len() => is_digit_b(q.as_bytes()[c + 1]),
        _ => false,
    };
    if !scheme.is_empty()
        && scheme != "http"
        && scheme != "https"
        && !looks_like_host_port
        && !q.contains(' ')
    {
        return None;
    }
    if starts_with_ci(q, "http://") {
        return Some(format!("https://{}", &q[7..]));
    }
    if starts_with_ci(q, "https://") {
        return Some(q.to_string());
    }
    if q.contains(' ') || !q.contains('.') {
        return Some(search_url(engine_id, q));
    }
    Some(format!("https://{q}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_ids_unique_default_exists() {
        let all = search_engines();
        assert_eq!(all.len(), 16);
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                assert_ne!(all[i].id, all[j].id);
            }
        }
        assert_eq!(search_by_id("").id, SEARCH_DEFAULT_ID);
        assert_eq!(search_by_id("nope").id, SEARCH_DEFAULT_ID);
    }

    #[test]
    fn search_every_template_is_https_with_one_placeholder() {
        for e in search_engines() {
            assert!(e.template.starts_with("https://"), "{}", e.id);
            assert_eq!(e.template.split("%s").count(), 2, "{}", e.id);
        }
    }

    #[test]
    fn search_query_is_encoded() {
        let url = search_url("baidu", "granblue raid");
        assert!(url.starts_with("https://www.baidu.com/s?wd="));
        assert!(url.contains("granblue+raid"));
        assert_eq!(url_encode_form("a&b=c"), "a%26b%3Dc");
        assert_eq!(url_encode_form("100%"), "100%25");
    }

    #[test]
    fn address_search_vs_url_decision() {
        assert_eq!(
            address_resolve("granblue raid", "duckduckgo").as_deref(),
            Some("https://duckduckgo.com/?q=granblue+raid")
        );
        assert_eq!(
            address_resolve("gbf.wiki", "duckduckgo").as_deref(),
            Some("https://gbf.wiki")
        );
        assert_eq!(
            address_resolve("http://example.com/x", "duckduckgo").as_deref(),
            Some("https://example.com/x")
        );
        assert_eq!(
            address_resolve("https://example.com/x", "duckduckgo").as_deref(),
            Some("https://example.com/x")
        );
        assert_eq!(
            address_resolve("example.com:8080/x", "duckduckgo").as_deref(),
            Some("https://example.com:8080/x")
        );
        assert_eq!(
            address_resolve("localhost", "duckduckgo").as_deref(),
            Some("https://duckduckgo.com/?q=localhost")
        );
    }

    #[test]
    fn address_non_web_schemes_blocked_empty_ignored() {
        assert!(address_resolve("javascript:alert(1)", "duckduckgo").is_none());
        assert!(address_resolve("file:///sdcard/x.html", "duckduckgo").is_none());
        assert!(address_resolve("intent://x", "duckduckgo").is_none());
        assert!(address_resolve("", "duckduckgo").is_none());
        assert!(address_resolve("   ", "duckduckgo").is_none());
    }
}
