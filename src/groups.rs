//! Port of the pure parts of Gz TabGroups.kt and Profiles.kt, via
//! gzb. Kotlin persists both as JSON in SharedPreferences and mints
//! ids from System.nanoTime()/currentTimeMillis() in base 36;
//! persistence is Android and ids are passed in here, so the logic
//! is testable. Colors are ARGB ints, same values as Kotlin.
//!
//! Difference from gzb: name-taken comparison is Unicode
//! case-insensitive like Kotlin `equals(ignoreCase = true)` (gzb was
//! ASCII only).

use crate::text::eq_ci_unicode;

// ---------- Tab groups ----------

#[derive(Clone, Debug, PartialEq)]
pub struct TabGroup {
    pub id: String,
    pub name: String,
    pub color: i64,
    pub collapsed: bool,
}

pub fn tab_group_palette() -> Vec<i64> {
    vec![
        0xFF64B5F6, 0xFF81C784, 0xFFFFB74D, 0xFFBA68C8, 0xFFE57373,
        0xFF4DB6AC, 0xFFF06292,
    ]
}

pub fn tab_group_palette_names() -> Vec<&'static str> {
    vec!["Blue", "Green", "Orange", "Purple", "Red", "Teal", "Pink"]
}

pub fn tab_group_get(items: &[TabGroup], id: &str) -> Option<TabGroup> {
    if id.is_empty() {
        return None;
    }
    items.iter().find(|g| g.id == id).cloned()
}

/// Case-insensitive; except_id "" means no exception. (Kotlin
/// compares object identity for the exception; ids are unique, so
/// id works.)
pub fn tab_group_name_taken(items: &[TabGroup], name: &str, except_id: &str) -> bool {
    items
        .iter()
        .any(|g| g.id != except_id && eq_ci_unicode(&g.name, name))
}

/// Color cycles through the palette by current list size, as in Kotlin.
pub fn tab_group_add(mut items: Vec<TabGroup>, id: &str, name: &str) -> Vec<TabGroup> {
    let palette = tab_group_palette();
    let color = palette[items.len() % palette.len()];
    items.push(TabGroup {
        id: id.to_string(),
        name: name.to_string(),
        color,
        collapsed: false,
    });
    items
}

pub fn tab_group_remove(items: Vec<TabGroup>, id: &str) -> Vec<TabGroup> {
    items.into_iter().filter(|g| g.id != id).collect()
}

/// Puts the group at index `to` (the index the target group had
/// before the move), matching TabGroupStore.move.
pub fn tab_group_move(items: Vec<TabGroup>, id: &str, to: usize) -> Vec<TabGroup> {
    let from = items.iter().position(|g| g.id == id);
    let from = match from {
        Some(f) if to < items.len() && f != to => f,
        _ => return items,
    };
    let moved = items[from].clone();
    let rest = tab_group_remove(items, id);
    let mut out = Vec::with_capacity(rest.len() + 1);
    for (j, g) in rest.into_iter().enumerate() {
        if j == to {
            out.push(moved.clone());
        }
        out.push(g);
    }
    if to >= out.len() {
        out.push(moved);
    }
    out
}

// ---------- Profiles ----------

/// A browsing profile: its own cookies, logins and site data. "Main"
/// is not in the list: it is the default storage (id "").
#[derive(Clone, Debug, PartialEq)]
pub struct BrowserProfile {
    pub id: String,
    pub name: String,
    pub color: i64,
}

pub const PROFILE_MAIN_DEFAULT_NAME: &str = "Main";
pub const PROFILE_MAIN_DEFAULT_COLOR: i64 = 0xFF607D8B;

pub fn profile_palette() -> Vec<i64> {
    vec![
        0xFFE57373, 0xFF81C784, 0xFFFFB74D, 0xFFBA68C8, 0xFF4DB6AC,
        0xFFF06292,
    ]
}

pub fn profile_palette_names() -> Vec<&'static str> {
    vec!["Red", "Green", "Orange", "Purple", "Teal", "Pink"]
}

pub fn profile_get(items: &[BrowserProfile], id: &str) -> Option<BrowserProfile> {
    items.iter().find(|p| p.id == id).cloned()
}

/// True when name is already used by Main or another profile.
/// except_id "" skips Main itself, matching Kotlin's exceptId = "".
pub fn profile_name_taken(
    items: &[BrowserProfile],
    main_name: &str,
    name: &str,
    except_id: &str,
) -> bool {
    if !except_id.is_empty() && eq_ci_unicode(main_name, name) {
        return true;
    }
    items
        .iter()
        .any(|p| p.id != except_id && eq_ci_unicode(&p.name, name))
}

pub fn profile_add(
    mut items: Vec<BrowserProfile>,
    id: &str,
    name: &str,
) -> Vec<BrowserProfile> {
    let palette = profile_palette();
    let color = palette[items.len() % palette.len()];
    items.push(BrowserProfile {
        id: id.to_string(),
        name: name.to_string(),
        color,
    });
    items
}

pub fn profile_remove(items: Vec<BrowserProfile>, id: &str) -> Vec<BrowserProfile> {
    items.into_iter().filter(|p| p.id != id).collect()
}

/// Kotlin runs these through L10n.tr; use profile_name_of_lang in
/// l10n.rs for the translated version.
pub fn profile_name_of(items: &[BrowserProfile], main_name: &str, id: &str) -> String {
    if id.is_empty() {
        return main_name.to_string();
    }
    match profile_get(items, id) {
        Some(p) => p.name,
        None => "Profile".to_string(),
    }
}

pub fn profile_color_of(items: &[BrowserProfile], main_color: i64, id: &str) -> i64 {
    if id.is_empty() {
        return main_color;
    }
    match profile_get(items, id) {
        Some(p) => p.color,
        None => PROFILE_MAIN_DEFAULT_COLOR,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tape;

    #[test]
    fn tab_groups_add_cycles_palette_get_name_taken() {
        let mut items = Vec::new();
        items = tab_group_add(items, "g1", "Raid");
        items = tab_group_add(items, "g2", "Wiki");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].color, tab_group_palette()[0]);
        assert_eq!(items[1].color, tab_group_palette()[1]);
        assert!(tab_group_get(&items, "g2").is_some());
        assert!(tab_group_get(&items, "").is_none());
        assert!(tab_group_get(&items, "nope").is_none());
        assert!(tab_group_name_taken(&items, "raid", ""));
        assert!(!tab_group_name_taken(&items, "raid", "g1"));
        assert!(!tab_group_name_taken(&items, "Farm", ""));
    }

    #[test]
    fn tab_groups_move_and_remove() {
        let mut items = Vec::new();
        items = tab_group_add(items, "g1", "A");
        items = tab_group_add(items, "g2", "B");
        items = tab_group_add(items, "g3", "C");
        let moved = tab_group_move(items.clone(), "g1", 2);
        assert_eq!(moved[0].id, "g2");
        assert_eq!(moved[1].id, "g3");
        assert_eq!(moved[2].id, "g1");
        let back = tab_group_move(moved, "g1", 0);
        assert_eq!(back[0].id, "g1");
        assert_eq!(back[2].id, "g3");
        assert_eq!(tab_group_move(items.clone(), "nope", 0).len(), 3);
        assert_eq!(tab_group_remove(items, "g2").len(), 2);
    }

    #[test]
    fn profiles_main_add_name_taken_lookups() {
        let mut items = Vec::new();
        items = profile_add(items, "p1", "Alt");
        items = profile_add(items, "p2", "Farm");
        assert_eq!(items[0].color, profile_palette()[0]);
        assert_eq!(profile_name_of(&items, "Main", ""), "Main");
        assert_eq!(profile_name_of(&items, "Main", "p1"), "Alt");
        assert_eq!(profile_name_of(&items, "Main", "gone"), "Profile");
        assert_eq!(
            profile_color_of(&items, PROFILE_MAIN_DEFAULT_COLOR, ""),
            PROFILE_MAIN_DEFAULT_COLOR
        );
        assert_eq!(
            profile_color_of(&items, PROFILE_MAIN_DEFAULT_COLOR, "gone"),
            PROFILE_MAIN_DEFAULT_COLOR
        );
        assert!(profile_name_taken(&items, "Main", "main", "p1"));
        assert!(!profile_name_taken(&items, "Main", "main", ""));
        assert!(profile_name_taken(&items, "Main", "ALT", ""));
        assert!(!profile_name_taken(&items, "Main", "alt", "p1"));
        assert_eq!(profile_remove(items, "p1").len(), 1);
    }

    #[test]
    fn groups_property_palette_color_always_from_palette() {
        for seed in 0..1000u64 {
            let mut random = Tape::new(seed);
            let mut items = Vec::new();
            let n = random.pick(30);
            for i in 0..n {
                items = tab_group_add(items, &format!("g{i}"), &format!("G{i}"));
            }
            let palette = tab_group_palette();
            for g in &items {
                assert!(palette.contains(&g.color), "seed {seed}");
            }
        }
    }
}
