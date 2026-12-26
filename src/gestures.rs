//! Port of the pure gesture map and threshold logic from Gz
//! `Gestures.kt` (v0.0.53). Android `MotionEvent` and `SystemClock`
//! stay on the Kotlin side; this module provides the tables, bookmark
//! action encoding/decoding, localized label lookup, and the pure
//! swipe-classification geometry.

use crate::l10n::l10n_tr;

pub const BM_PREFIX: &str = "bm:";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GestureDef {
    pub key: &'static str,
    pub label: &'static str,
    pub default_action: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GestureAction {
    pub key: &'static str,
    pub label: &'static str,
}

/// All 14 gestures from `GestureMap.GESTURES`.
pub fn gesture_defs() -> Vec<GestureDef> {
    vec![
        GestureDef { key: "edge_left_top", label: "Swipe in from the left edge, upper half", default_action: "none" },
        GestureDef { key: "edge_left_bottom", label: "Swipe in from the left edge, lower half", default_action: "none" },
        GestureDef { key: "edge_right_top", label: "Swipe in from the right edge, upper half", default_action: "none" },
        GestureDef { key: "edge_right_bottom", label: "Swipe in from the right edge, lower half", default_action: "none" },
        GestureDef { key: "bar_left", label: "Swipe left on the address bar", default_action: "none" },
        GestureDef { key: "bar_right", label: "Swipe right on the address bar", default_action: "none" },
        GestureDef { key: "bar_double", label: "Double-tap the address bar", default_action: "none" },
        GestureDef { key: "dock_up", label: "Swipe up on the bottom bar", default_action: "none" },
        GestureDef { key: "dock_down", label: "Swipe down on the bottom bar", default_action: "none" },
        GestureDef { key: "two_up", label: "Two fingers swipe up", default_action: "none" },
        GestureDef { key: "two_down", label: "Two fingers swipe down", default_action: "none" },
        GestureDef { key: "three_up", label: "Three fingers swipe up", default_action: "none" },
        GestureDef { key: "three_down", label: "Three fingers swipe down", default_action: "none" },
        GestureDef { key: "three_tap", label: "Three-finger tap", default_action: "none" },
    ]
}

/// All 22 actions from `GestureMap.ACTIONS`.
pub fn gesture_actions() -> Vec<GestureAction> {
    vec![
        GestureAction { key: "none", label: "Nothing" },
        GestureAction { key: "back", label: "Back" },
        GestureAction { key: "forward", label: "Forward" },
        GestureAction { key: "reload", label: "Reload" },
        GestureAction { key: "home", label: "Home" },
        GestureAction { key: "next_tab", label: "Next tab" },
        GestureAction { key: "prev_tab", label: "Previous tab" },
        GestureAction { key: "new_tab", label: "New tab" },
        GestureAction { key: "close_tab", label: "Close tab" },
        GestureAction { key: "tabs", label: "Tabs overview" },
        GestureAction { key: "menu", label: "Menu" },
        GestureAction { key: "drawer", label: "Edge drawer" },
        GestureAction { key: "top", label: "Scroll to top" },
        GestureAction { key: "bottom", label: "Scroll to bottom" },
        GestureAction { key: "fullscreen", label: "Full screen on / off" },
        GestureAction { key: "desktop", label: "Desktop site on / off" },
        GestureAction { key: "screenshot", label: "Screenshot" },
        GestureAction { key: "find", label: "Find in page" },
        GestureAction { key: "notes", label: "Notes on / off" },
        GestureAction { key: "drops", label: "Drop tracker on / off" },
        GestureAction { key: "spark", label: "Spark calculator" },
        GestureAction { key: "exit", label: "Exit Gz Browser" },
    ]
}

/// Encode a bookmark gesture action: `"bm:" + label + '\u{0001}' + url`.
pub fn bm_action(label: &str, url: &str) -> String {
    format!("{BM_PREFIX}{label}\u{0001}{url}")
}

/// Extract the label part from a bookmark gesture action.
pub fn bm_label(action: &str) -> String {
    let rest = action.strip_prefix(BM_PREFIX).unwrap_or(action);
    match rest.find('\u{0001}') {
        Some(idx) => rest[..idx].to_string(),
        None => rest.to_string(),
    }
}

/// Extract the URL part from a bookmark gesture action.
pub fn bm_url(action: &str) -> String {
    match action.find('\u{0001}') {
        Some(idx) => action[idx + 1..].to_string(),
        None => String::new(),
    }
}

/// Localized label for a gesture action, matching `GestureMap.label`.
pub fn gesture_action_label(action: &str, lang: &str) -> String {
    if action.starts_with(BM_PREFIX) {
        let lbl = bm_label(action);
        let display = if lbl.trim().is_empty() {
            bm_url(action)
        } else {
            lbl
        };
        let tmpl = l10n_tr(lang, "Bookmark: %s");
        return tmpl.replacen("%s", &display, 1);
    }
    let raw = gesture_actions()
        .into_iter()
        .find(|a| a.key == action)
        .map(|a| a.label)
        .unwrap_or("Nothing");
    l10n_tr(lang, raw)
}

/// Choose the edge gesture key for an initial edge touch.
pub fn classify_edge_key(is_left: bool, y: f32, height: f32, split_frac: f32) -> &'static str {
    let upper = y < split_frac * height;
    match (is_left, upper) {
        (true, true) => "edge_left_top",
        (true, false) => "edge_left_bottom",
        (false, true) => "edge_right_top",
        (false, false) => "edge_right_bottom",
    }
}

/// True when an edge drag should be claimed early (14dp inward threshold).
pub fn is_edge_claim(is_left: bool, dx: f32, dy: f32, density: f32) -> bool {
    let inward = if is_left { dx } else { -dx };
    inward > 14.0 * density && dy.abs() < inward * 0.8
}

/// True when a claimed edge swipe has travelled far enough to fire (56dp).
pub fn is_edge_fire(is_left: bool, dx: f32, density: f32) -> bool {
    if is_left {
        dx >= 56.0 * density
    } else {
        -dx >= 56.0 * density
    }
}

/// Classify a horizontal swipe on the address bar (48dp threshold).
pub fn classify_bar_swipe(dx: f32, dy: f32, density: f32) -> Option<&'static str> {
    if dx.abs() > 48.0 * density && dy.abs() < dx.abs() * 0.6 {
        Some(if dx < 0.0 { "bar_left" } else { "bar_right" })
    } else {
        None
    }
}

/// Classify a vertical swipe on the bottom bar (36dp threshold).
pub fn classify_dock_swipe(dx: f32, dy: f32, density: f32) -> Option<&'static str> {
    if dy.abs() > 36.0 * density && dx.abs() < dy.abs() * 0.6 {
        Some(if dy < 0.0 { "dock_up" } else { "dock_down" })
    } else {
        None
    }
}

/// Classify a 2- or 3-finger vertical swipe (90dp threshold, ignoring
/// pinches where `|spread_delta| > 60dp`).
pub fn classify_multi_swipe(
    fingers: usize,
    dx: f32,
    dy: f32,
    spread_delta: f32,
    density: f32,
) -> Option<&'static str> {
    if fingers != 2 && fingers != 3 {
        return None;
    }
    if spread_delta.abs() > 60.0 * density {
        return None;
    }
    if dy.abs() > 90.0 * density && dx.abs() < dy.abs() * 0.6 {
        match (fingers, dy < 0.0) {
            (2, true) => Some("two_up"),
            (2, false) => Some("two_down"),
            (3, true) => Some("three_up"),
            (3, false) => Some("three_down"),
            _ => None,
        }
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gesture_table_counts_and_unique_keys() {
        let defs = gesture_defs();
        let actions = gesture_actions();
        assert_eq!(defs.len(), 14);
        assert_eq!(actions.len(), 22);
        for (i, d) in defs.iter().enumerate() {
            assert_eq!(d.default_action, "none");
            for j in i + 1..defs.len() {
                assert_ne!(defs[i].key, defs[j].key);
            }
        }
        for (i, _) in actions.iter().enumerate() {
            for j in i + 1..actions.len() {
                assert_ne!(actions[i].key, actions[j].key);
            }
        }
    }

    #[test]
    fn bm_action_round_trip_and_labels() {
        let act = bm_action("Wiki", "https://gbf.wiki");
        assert_eq!(act, "bm:Wiki\u{0001}https://gbf.wiki");
        assert_eq!(bm_label(&act), "Wiki");
        assert_eq!(bm_url(&act), "https://gbf.wiki");
        assert_eq!(gesture_action_label(&act, "en"), "Bookmark: Wiki");

        let blank_lbl = bm_action("  ", "https://example.com");
        assert_eq!(
            gesture_action_label(&blank_lbl, "en"),
            "Bookmark: https://example.com"
        );
        assert_eq!(gesture_action_label("back", "en"), "Back");
        assert_eq!(gesture_action_label("unknown_key", "en"), "Nothing");
    }

    #[test]
    fn swipe_thresholds_and_pinch_rejection() {
        let d = 2.0;
        assert_eq!(classify_edge_key(true, 100.0, 1000.0, 0.5), "edge_left_top");
        assert_eq!(classify_edge_key(false, 600.0, 1000.0, 0.5), "edge_right_bottom");
        assert!(is_edge_claim(true, 30.0, 5.0, d));
        assert!(!is_edge_claim(true, 20.0, 5.0, d));
        assert!(is_edge_fire(false, -112.0, d));
        assert!(!is_edge_fire(false, -100.0, d));

        assert_eq!(classify_bar_swipe(-100.0, 10.0, d), Some("bar_left"));
        assert_eq!(classify_bar_swipe(100.0, 10.0, d), Some("bar_right"));
        assert_eq!(classify_bar_swipe(80.0, 10.0, d), None);

        assert_eq!(classify_dock_swipe(5.0, -80.0, d), Some("dock_up"));
        assert_eq!(classify_dock_swipe(5.0, 80.0, d), Some("dock_down"));
        assert_eq!(classify_dock_swipe(5.0, 60.0, d), None);

        assert_eq!(classify_multi_swipe(2, 10.0, -200.0, 10.0, d), Some("two_up"));
        assert_eq!(classify_multi_swipe(3, 10.0, 200.0, 10.0, d), Some("three_down"));
        // Pinch rejected when |spread_delta| > 60dp.
        assert_eq!(classify_multi_swipe(2, 10.0, -200.0, 130.0, d), None);
        assert_eq!(classify_multi_swipe(4, 10.0, -200.0, 0.0, d), None);
    }
}
