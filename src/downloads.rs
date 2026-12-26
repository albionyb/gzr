//! Port of the pure parts of Gz Downloads.kt plus cleanName() from
//! MainActivity.kt, via gzb. Kotlin persists the list as JSON in
//! SharedPreferences and guesses file names with
//! android.webkit.URLUtil; both are Android APIs, so persistence and
//! name guessing stay out. What ports: the item model, newest-first
//! list with a 200 cap, clear-finished, any-running, the
//! interrupted-download fix on load, and file-name sanitization.

use crate::text::take_bytes;

pub const DL_RUNNING: u64 = 0;
pub const DL_DONE: u64 = 1;
pub const DL_FAILED: u64 = 2;
pub const DL_CANCELED: u64 = 3;
pub const DL_MAX_ITEMS: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub struct DlItem {
    pub id: i64,
    pub name: String,
    pub url: String,
    pub referer: String,
    pub mime: String,
    pub size: i64,
    pub time: i64,
    pub state: u64,
    pub uri: String,
    /// Kotlin/gzb field `where`; `where` is a Rust keyword.
    pub where_: String,
    pub note: String,
    pub profile: String,
    pub done: i64,
}

pub fn dl_item(id: i64, name: &str, url: &str, state: u64) -> DlItem {
    DlItem {
        id,
        name: name.to_string(),
        url: url.to_string(),
        referer: String::new(),
        mime: String::new(),
        size: -1,
        time: 0,
        state,
        uri: String::new(),
        where_: String::new(),
        note: String::new(),
        profile: String::new(),
        done: 0,
    }
}

/// MainActivity.cleanName: replace path-hostile and control chars
/// with "_", trim, strip leading dots, cap at 100, fall back to "file".
pub fn dl_clean_name(n: &str) -> String {
    let mut out = Vec::with_capacity(n.len());
    for &b in n.as_bytes() {
        if matches!(b, b'\\' | b'/' | b':' | b'*' | b'?' | b'"' | b'<' | b'>' | b'|')
            || b < 32
            || b == 127
        {
            out.push(b'_');
        } else {
            out.push(b);
        }
    }
    let raw = String::from_utf8_lossy(&out);
    let trimmed = raw.trim();
    let stripped = trimmed.trim_start_matches('.');
    let cleaned = take_bytes(stripped, 100);
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        return "file".to_string();
    }
    cleaned
}

/// DownloadStore.add: newest first, oldest dropped past the cap.
pub fn dl_add(items: Vec<DlItem>, item: DlItem) -> Vec<DlItem> {
    let mut out = Vec::with_capacity((items.len() + 1).min(DL_MAX_ITEMS));
    out.push(item);
    for it in items {
        if out.len() >= DL_MAX_ITEMS {
            break;
        }
        out.push(it);
    }
    out
}

pub fn dl_remove(items: Vec<DlItem>, id: i64) -> Vec<DlItem> {
    items.into_iter().filter(|it| it.id != id).collect()
}

/// Removes everything that is not downloading right now.
pub fn dl_clear_finished(items: Vec<DlItem>) -> Vec<DlItem> {
    items
        .into_iter()
        .filter(|it| it.state == DL_RUNNING)
        .collect()
}

pub fn dl_any_running(items: &[DlItem]) -> bool {
    items.iter().any(|it| it.state == DL_RUNNING)
}

/// The load-time fix in DownloadStore.init: a download that was still
/// RUNNING when the app closed becomes FAILED/"Interrupted", and a
/// DONE item reports done = max(size, 0).
pub fn dl_restore_fix(item: DlItem) -> DlItem {
    let mut fixed = item;
    if fixed.state == DL_RUNNING {
        fixed.state = DL_FAILED;
        fixed.note = "Interrupted".to_string();
    }
    if fixed.state == DL_DONE {
        fixed.done = if fixed.size > 0 { fixed.size } else { 0 };
    }
    fixed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tape;

    #[test]
    fn downloads_clean_name() {
        assert_eq!(dl_clean_name("report.pdf"), "report.pdf");
        assert_eq!(
            dl_clean_name("a/b\\c:d*e?f\"g<h>i|j.txt"),
            "a_b_c_d_e_f_g_h_i_j.txt"
        );
        assert_eq!(dl_clean_name("...hidden"), "hidden");
        assert_eq!(dl_clean_name("  spaced.txt  "), "spaced.txt");
        assert_eq!(dl_clean_name(""), "file");
        assert_eq!(dl_clean_name(".."), "file");
        assert_eq!(dl_clean_name("///"), "___");
        let long = dl_clean_name(&format!("{}.txt", "a".repeat(116)));
        assert_eq!(long.len(), 100);
    }

    #[test]
    fn downloads_newest_first_with_cap() {
        let mut items = Vec::new();
        for i in 0..205i64 {
            items = dl_add(
                items,
                dl_item(i, &format!("f{i}"), "https://x.example/f", DL_DONE),
            );
        }
        assert_eq!(items.len(), 200);
        assert_eq!(items[0].id, 204);
        assert_eq!(items[199].id, 5);
    }

    #[test]
    fn downloads_remove_clear_finished_any_running() {
        let mut items = Vec::new();
        items = dl_add(items, dl_item(1, "a", "https://x.example/a", DL_DONE));
        items = dl_add(items, dl_item(2, "b", "https://x.example/b", DL_RUNNING));
        items = dl_add(items, dl_item(3, "c", "https://x.example/c", DL_FAILED));
        assert!(dl_any_running(&items));
        let kept = dl_clear_finished(items.clone());
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].id, 2);
        let removed = dl_remove(items, 2);
        assert_eq!(removed.len(), 2);
        assert!(!dl_any_running(&removed));
    }

    #[test]
    fn downloads_restore_fix() {
        let running = dl_restore_fix(dl_item(1, "a", "https://x.example/a", DL_RUNNING));
        assert_eq!(running.state, DL_FAILED);
        assert_eq!(running.note, "Interrupted");
        let mut done_item = dl_item(2, "b", "https://x.example/b", DL_DONE);
        done_item.size = 1234;
        assert_eq!(dl_restore_fix(done_item).done, 1234);
    }

    #[test]
    fn downloads_property_cleaned_name_has_no_hostile_chars() {
        for seed in 0..1000u64 {
            let mut random = Tape::new(seed);
            let n = random.pick(60);
            let buf: Vec<u8> = (0..n).map(|_| (1 + random.pick(127)) as u8).collect();
            let input = String::from_utf8_lossy(&buf);
            let cleaned = dl_clean_name(&input);
            assert!(!cleaned.is_empty(), "seed {seed}");
            assert!(cleaned.len() <= 100, "seed {seed}: {cleaned}");
            assert!(!cleaned.contains('/'), "seed {seed}: {cleaned}");
            assert!(!cleaned.contains('\\'), "seed {seed}: {cleaned}");
            assert!(!cleaned.starts_with('.'), "seed {seed}: {cleaned}");
        }
    }
}
