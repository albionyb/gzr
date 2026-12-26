//! Port of the pure parts of Gz Bookmarks.kt, History.kt,
//! Shortcuts.kt and Notes.kt (notes + drop tracker), via gzb. Kotlin
//! persists all of these as JSON in SharedPreferences; that layer is
//! Android and stays out. What ports: the models, caps, dedup rules,
//! import bounds and the derived drop statistics. Timestamps and ids
//! are passed in by the caller instead of read from the clock, so
//! the logic is testable.

use crate::text::take_bytes;

// ---------- Bookmarks ----------

/// A bubble. If is_folder, children holds the folder's bookmarks and
/// url is unused. Kotlin uses children == null for non-folders; gzb
/// and gzr keep an explicit flag plus a (possibly empty) children list.
#[derive(Clone, Debug, PartialEq)]
pub struct Bookmark {
    pub label: String,
    pub url: String,
    pub color: i64,
    pub is_folder: bool,
    pub children: Vec<Bookmark>,
    pub icon: String,
    pub profile: String,
}

pub fn bookmark(label: &str, url: &str, color: i64) -> Bookmark {
    Bookmark {
        label: label.to_string(),
        url: url.to_string(),
        color,
        is_folder: false,
        children: Vec::new(),
        icon: String::new(),
        profile: String::new(),
    }
}

pub fn bookmark_folder(label: &str, color: i64, children: Vec<Bookmark>) -> Bookmark {
    Bookmark {
        label: label.to_string(),
        url: String::new(),
        color,
        is_folder: true,
        children,
        icon: String::new(),
        profile: String::new(),
    }
}

/// Import bounds from BookmarkStore.parseArray: nesting depth at most
/// 4, at most 1000 bookmarks total, label/icon/profile capped at 64,
/// url at 4096. Applied here as a sanitize pass over an already-built
/// tree; returns None when the tree breaks the depth/total budget
/// (Kotlin throws and the whole import is rejected).
pub fn bookmark_sanitize(items: Vec<Bookmark>) -> Option<Vec<Bookmark>> {
    let mut budget: usize = 1000;
    bookmark_sanitize_level(items, 0, &mut budget)
}

fn bookmark_sanitize_level(
    items: Vec<Bookmark>,
    depth: usize,
    budget: &mut usize,
) -> Option<Vec<Bookmark>> {
    if depth > 4 {
        return None;
    }
    let mut out = Vec::with_capacity(items.len());
    for b in items {
        if *budget == 0 {
            return None;
        }
        *budget -= 1;
        let kids = if b.is_folder {
            bookmark_sanitize_level(b.children, depth + 1, budget)?
        } else {
            Vec::new()
        };
        out.push(Bookmark {
            label: take_bytes(&b.label, 64),
            url: take_bytes(&b.url, 4096),
            color: b.color,
            is_folder: b.is_folder,
            children: kids,
            icon: take_bytes(&b.icon, 64),
            profile: take_bytes(&b.profile, 64),
        });
    }
    Some(out)
}

pub fn bookmark_folders(items: &[Bookmark]) -> Vec<Bookmark> {
    items.iter().filter(|b| b.is_folder).cloned().collect()
}

pub fn bookmark_count(items: &[Bookmark]) -> usize {
    let mut n = 0;
    for b in items {
        n += 1;
        if b.is_folder {
            n += bookmark_count(&b.children);
        }
    }
    n
}

// ---------- History ----------

#[derive(Clone, Debug, PartialEq)]
pub struct HistoryItem {
    pub title: String,
    pub url: String,
    pub time: i64,
}

pub const HISTORY_MAX_ITEMS: usize = 500;

/// HistoryStore.add: empty and about: URLs are skipped; re-visiting
/// the newest URL only refreshes its time; otherwise newest-first
/// with a 500 cap. (Kotlin dedups only against the first item, so
/// the same URL can appear again deeper in the list. Kept faithful.)
pub fn history_add(items: Vec<HistoryItem>, url: &str, now: i64) -> Vec<HistoryItem> {
    if url.is_empty() || url.starts_with("about:") {
        return items;
    }
    if !items.is_empty() && items[0].url == url {
        let mut out = Vec::with_capacity(items.len());
        out.push(HistoryItem {
            title: items[0].title.clone(),
            url: url.to_string(),
            time: now,
        });
        out.extend(items.into_iter().skip(1));
        return out;
    }
    let mut out = Vec::with_capacity((items.len() + 1).min(HISTORY_MAX_ITEMS));
    out.push(HistoryItem {
        title: String::new(),
        url: url.to_string(),
        time: now,
    });
    for it in items {
        if out.len() >= HISTORY_MAX_ITEMS {
            break;
        }
        out.push(it);
    }
    out
}

pub fn history_set_title(
    items: Vec<HistoryItem>,
    url: &str,
    title: &str,
) -> Vec<HistoryItem> {
    let mut done = false;
    items
        .into_iter()
        .map(|it| {
            if !done && it.url == url {
                done = true;
                HistoryItem {
                    title: title.to_string(),
                    url: url.to_string(),
                    time: it.time,
                }
            } else {
                it
            }
        })
        .collect()
}

pub fn history_remove(items: Vec<HistoryItem>, url: &str) -> Vec<HistoryItem> {
    items.into_iter().filter(|it| it.url != url).collect()
}

// ---------- Shortcuts ----------

#[derive(Clone, Debug, PartialEq)]
pub struct Shortcut {
    pub name: String,
    pub url: String,
    pub profile: String,
}

/// Tiles on the home screen; the defaults ShortcutStore seeds on
/// first run (and falls back to when stored JSON is unreadable).
pub fn shortcut_defaults() -> Vec<Shortcut> {
    vec![
        Shortcut { name: "mbga.jp".into(), url: "https://mbga.jp/".into(), profile: String::new() },
        Shortcut { name: "GBF Wiki".into(), url: "https://gbf.wiki/".into(), profile: String::new() },
        Shortcut { name: "X".into(), url: "https://x.com/".into(), profile: String::new() },
    ]
}

// ---------- Notes ----------

/// When toggle is true the note shows a red X / green check box
/// (done). A battle counter is total > 0: the box shows left, each
/// tap counts down, and at 0 the note is done. (The tap handling
/// itself lives in the Android UI and is not ported.)
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub id: i64,
    pub text: String,
    pub toggle: bool,
    pub done: bool,
    pub total: i64,
    pub left: i64,
}

pub fn note_new(id: i64, text: &str, count: i64) -> Note {
    Note {
        id,
        text: text.to_string(),
        toggle: true,
        done: false,
        total: count,
        left: count,
    }
}

// ---------- Drop tracker ----------

/// One tracked drop. log has one char per fight: '1' = it dropped,
/// '0' = no drop. Everything shown is derived from it, so Undo is
/// just dropping the last char.
#[derive(Clone, Debug, PartialEq)]
pub struct DropItem {
    pub id: i64,
    pub name: String,
    pub log: String,
}

pub fn drop_fights(item: &DropItem) -> usize {
    item.log.len()
}

pub fn drop_drops(item: &DropItem) -> usize {
    item.log.bytes().filter(|&b| b == b'1').count()
}

pub fn drop_since(item: &DropItem) -> usize {
    if drop_drops(item) == 0 {
        return item.log.len();
    }
    for i in (0..item.log.len()).rev() {
        if item.log.as_bytes()[i] == b'1' {
            return item.log.len() - 1 - i;
        }
    }
    item.log.len()
}

pub fn drop_average(item: &DropItem) -> f64 {
    let drops = drop_drops(item);
    if drops == 0 {
        return 0.0;
    }
    drop_fights(item) as f64 / drops as f64
}

pub fn drop_record(item: &DropItem, dropped: bool) -> DropItem {
    DropItem {
        id: item.id,
        name: item.name.clone(),
        log: format!("{}{}", item.log, if dropped { "1" } else { "0" }),
    }
}

pub fn drop_undo(item: &DropItem) -> DropItem {
    if item.log.is_empty() {
        return item.clone();
    }
    DropItem {
        id: item.id,
        name: item.name.clone(),
        log: item.log[..item.log.len() - 1].to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tape;

    #[test]
    fn bookmarks_folders_and_count() {
        let kids = vec![
            bookmark("Wiki", "https://gbf.wiki/", 1),
            bookmark("X", "https://x.com/", 2),
        ];
        let items = vec![
            bookmark("Game", "https://game.granbluefantasy.jp/", 3),
            bookmark_folder("Links", 4, kids),
        ];
        assert_eq!(bookmark_folders(&items).len(), 1);
        assert_eq!(bookmark_count(&items), 4);
    }

    #[test]
    fn bookmarks_sanitize_caps_and_bounds() {
        let items = vec![bookmark(&"a".repeat(76), "https://example.com/", 1)];
        let v = bookmark_sanitize(items).expect("within bounds");
        assert_eq!(v[0].label.len(), 64);
        // Nesting deeper than 4 folders is rejected whole.
        let mut deep = vec![bookmark("leaf", "https://example.com/", 1)];
        for _ in 0..6 {
            deep = vec![bookmark_folder("f", 1, deep)];
        }
        assert!(bookmark_sanitize(deep).is_none());
    }

    #[test]
    fn history_add_dedup_newest_skip_about() {
        let mut items = Vec::new();
        items = history_add(items, "https://a.example/", 100);
        items = history_add(items, "https://b.example/", 200);
        items = history_add(items, "https://b.example/", 300);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].url, "https://b.example/");
        assert_eq!(items[0].time, 300);
        items = history_add(items, "about:blank", 400);
        items = history_add(items, "", 400);
        assert_eq!(items.len(), 2);
        items = history_set_title(items, "https://a.example/", "A");
        assert_eq!(items[1].title, "A");
        items = history_remove(items, "https://b.example/");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].url, "https://a.example/");
    }

    #[test]
    fn history_cap_500() {
        let mut items = Vec::new();
        for i in 0..510i64 {
            items = history_add(items, &format!("https://x.example/{i}"), i);
        }
        assert_eq!(items.len(), 500);
        assert_eq!(items[0].url, "https://x.example/509");
    }

    #[test]
    fn shortcuts_defaults() {
        let items = shortcut_defaults();
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].url, "https://mbga.jp/");
        assert_eq!(items[1].name, "GBF Wiki");
    }

    #[test]
    fn notes_counter_model() {
        let n = note_new(7, "raid", 30);
        assert!(n.toggle && !n.done && n.total == 30 && n.left == 30);
    }

    #[test]
    fn drops_derived_stats_and_undo() {
        let mut item = DropItem { id: 1, name: "weapon".into(), log: String::new() };
        item = drop_record(&item, false);
        item = drop_record(&item, false);
        item = drop_record(&item, true);
        item = drop_record(&item, false);
        assert_eq!(drop_fights(&item), 4);
        assert_eq!(drop_drops(&item), 1);
        assert_eq!(drop_since(&item), 1);
        assert_eq!(drop_average(&item), 4.0);
        item = drop_undo(&item);
        assert_eq!(drop_since(&item), 0);
        let fresh = DropItem { id: 2, name: "x".into(), log: "000".into() };
        assert_eq!(drop_since(&fresh), 3);
        assert_eq!(drop_average(&fresh), 0.0);
    }

    #[test]
    fn history_property_cap_and_newest_hold() {
        for seed in 0..200u64 {
            let mut random = Tape::new(seed);
            let mut items = Vec::new();
            let n = random.pick(600);
            for i in 0..n {
                let url = format!("https://x.example/{}", random.pick(50));
                items = history_add(items, &url, i as i64);
            }
            assert!(items.len() <= HISTORY_MAX_ITEMS, "seed {seed}");
            if items.len() > 1 {
                assert_ne!(items[0].url, items[1].url, "seed {seed}");
            }
        }
    }
}
