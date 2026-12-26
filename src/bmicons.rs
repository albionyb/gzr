//! Port of Gz BmIcons.kt (v0.0.53), via gzb: custom Granblue-style
//! bookmark icons. Kotlin stores R.drawable resource ids
//! (Android-specific ints); here res is the drawable resource NAME
//! ("ic_bm_raid"), which an Android shell would resolve back to an
//! id. Order is picker order. Tables extracted mechanically from
//! gzb and count-checked (13 picker + 12 tool) by the tests below.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BmIcon {
    pub key: &'static str,
    pub name: &'static str,
    pub res: &'static str,
}

pub fn bm_icons() -> Vec<BmIcon> {
    vec![
        BmIcon { key: "raid", name: "Raid", res: "ic_bm_raid" },
        BmIcon { key: "trial", name: "Trial Battle", res: "ic_bm_trial" },
        BmIcon { key: "pending", name: "Pending", res: "ic_bm_pending" },
        BmIcon { key: "home", name: "Home", res: "ic_bm_home" },
        BmIcon { key: "inventory", name: "Inventory", res: "ic_bm_inventory" },
        BmIcon { key: "supply", name: "Supply", res: "ic_bm_supply" },
        BmIcon { key: "shop", name: "Shop", res: "ic_bm_shop" },
        BmIcon { key: "gacha", name: "Gacha", res: "ic_bm_gacha" },
        BmIcon { key: "quest", name: "Quest", res: "ic_bm_quest" },
        BmIcon { key: "sandbox", name: "Arcarum Sandbox", res: "ic_bm_sandbox" },
        BmIcon { key: "solomon", name: "Evoking Solomonis", res: "ic_bm_solomon" },
        BmIcon { key: "crate", name: "Crate", res: "ic_bm_crate" },
        BmIcon { key: "stash", name: "Stash", res: "ic_bm_stash" },
    ]
}

pub const BM_SCREENSHOT_RES: &str = "ic_bm_shot";

/// Icons for tool bubbles (not shown in the picker): key -> drawable name.
pub fn bm_tool_icons() -> Vec<BmIcon> {
    vec![
        BmIcon { key: "t_notes", name: "", res: "ic_m_notes" },
        BmIcon { key: "t_drops", name: "", res: "ic_m_drop" },
        BmIcon { key: "t_spark", name: "", res: "ic_m_spark" },
        BmIcon { key: "t_reload", name: "", res: "ic_nav_reload" },
        BmIcon { key: "t_screenshot", name: "", res: "ic_bm_shot" },
        BmIcon { key: "t_fullscreen", name: "", res: "ic_m_full" },
        BmIcon { key: "t_find", name: "", res: "ic_m_find" },
        BmIcon { key: "t_desktop", name: "", res: "ic_m_desktop" },
        BmIcon { key: "t_menu", name: "", res: "ic_nav_menu" },
        BmIcon { key: "t_history", name: "", res: "ic_m_history" },
        BmIcon { key: "t_downloads", name: "", res: "ic_m_download" },
        BmIcon { key: "t_settings", name: "", res: "ic_m_settings" },
    ]
}

/// Kotlin BmIcons.toolKey: "t_<tool>" when that tool icon exists, else "".
pub fn bm_tool_key(tool: &str) -> String {
    let key = format!("t_{tool}");
    if bm_tool_icons().iter().any(|i| i.key == key) {
        key
    } else {
        String::new()
    }
}

/// Kotlin BmIcons.res: picker icons first, then tool icons, else None.
pub fn bm_res(key: &str) -> Option<&'static str> {
    bm_icons()
        .into_iter()
        .chain(bm_tool_icons())
        .find(|i| i.key == key)
        .map(|i| i.res)
}

/// Kotlin BmIcons.name: picker display name, "" for anything else
/// (tool icons have no display name).
pub fn bm_name(key: &str) -> &'static str {
    bm_icons()
        .into_iter()
        .find(|i| i.key == key)
        .map(|i| i.name)
        .unwrap_or("")
}

/// Kotlin BmIcons.short: shortened labels for the three long names.
pub fn bm_short(key: &str) -> &'static str {
    match key {
        "sandbox" => "Sandbox",
        "solomon" => "Solomon",
        "trial" => "Trial",
        _ => bm_name(key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bmicons_counts_and_picker_order() {
        assert_eq!(bm_icons().len(), 13);
        assert_eq!(bm_tool_icons().len(), 12);
        assert_eq!(bm_icons()[0].key, "raid");
        assert_eq!(bm_icons()[12].key, "stash");
        assert_eq!(BM_SCREENSHOT_RES, "ic_bm_shot");
        // Keys unique across picker and tool icons.
        for a in bm_icons() {
            for b in bm_tool_icons() {
                assert_ne!(a.key, b.key);
            }
        }
    }

    #[test]
    fn bmicons_tool_key() {
        assert_eq!(bm_tool_key("notes"), "t_notes");
        assert_eq!(bm_tool_key("screenshot"), "t_screenshot");
        assert_eq!(bm_tool_key("settings"), "t_settings");
        assert_eq!(bm_tool_key("raid"), "");
        assert_eq!(bm_tool_key(""), "");
        assert_eq!(bm_tool_key("nope"), "");
    }

    #[test]
    fn bmicons_res_name_short() {
        assert_eq!(bm_res("raid"), Some("ic_bm_raid"));
        assert_eq!(bm_res("sandbox"), Some("ic_bm_sandbox"));
        assert_eq!(bm_res("t_spark"), Some("ic_m_spark"));
        assert_eq!(bm_res("t_screenshot"), Some(BM_SCREENSHOT_RES));
        assert!(bm_res("nope").is_none());
        assert!(bm_res("").is_none());
        assert_eq!(bm_name("trial"), "Trial Battle");
        assert_eq!(bm_name("solomon"), "Evoking Solomonis");
        assert_eq!(bm_name("t_notes"), "");
        assert_eq!(bm_name("nope"), "");
        assert_eq!(bm_short("sandbox"), "Sandbox");
        assert_eq!(bm_short("solomon"), "Solomon");
        assert_eq!(bm_short("trial"), "Trial");
        assert_eq!(bm_short("raid"), "Raid");
        assert_eq!(bm_short("nope"), "");
    }
}
