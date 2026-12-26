//! Port of Gz Theme.kt (v0.0.53) plus the pure resolve logic from
//! MainActivity.applyTheme()/themeColorOf()/presetIndex(), via gzb.
//! Colors are ARGB with the 0xFF alpha Kotlin's h() applies, stored
//! in i64 like the palettes in groups.rs. Overrides live in Android
//! prefs in Gz ("tc_<key>", "theme_accent", 0 = use the preset's own
//! color); here the override value is a parameter. Preset/slot/swatch
//! tables were extracted mechanically from gzb and count-checked
//! (6 presets, 11 slots, 15 swatches) by the tests below.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemePreset {
    pub name: &'static str,
    pub bg: i64, pub surface: i64, pub dock: i64, pub border: i64,
    pub ice: i64, pub muted: i64, pub text: i64,
    pub tile: i64, pub edge: i64, pub div: i64, pub tile2: i64,
    pub accent: i64,
}

pub fn theme_presets() -> Vec<ThemePreset> {
    vec![
        ThemePreset { name: "Ocean", bg: 0xFF0B1626, surface: 0xFF12263F, dock: 0xFF0F2036, border: 0xFF1F4468, ice: 0xFFCFEEFF, muted: 0xFF7FA6C2, text: 0xFFE6F6FF, tile: 0xFF0F2A45, edge: 0xFF8FD3F0, div: 0xFF1A3652, tile2: 0xFF1B3A5C, accent: 0xFF3FB7E8 },
        ThemePreset { name: "Midnight", bg: 0xFF111216, surface: 0xFF1B1D23, dock: 0xFF16181D, border: 0xFF30343D, ice: 0xFFE4E6EB, muted: 0xFF8D93A0, text: 0xFFF1F2F5, tile: 0xFF20232B, edge: 0xFFA9B0BD, div: 0xFF262932, tile2: 0xFF2A2E38, accent: 0xFF5AA9FF },
        ThemePreset { name: "AMOLED black", bg: 0xFF000000, surface: 0xFF0D0D10, dock: 0xFF060608, border: 0xFF24262C, ice: 0xFFE6E6E6, muted: 0xFF8A8D94, text: 0xFFF2F2F2, tile: 0xFF15161A, edge: 0xFFA0A4AD, div: 0xFF1B1C20, tile2: 0xFF1E2025, accent: 0xFF3FB7E8 },
        ThemePreset { name: "Violet", bg: 0xFF14101F, surface: 0xFF211A33, dock: 0xFF1B1529, border: 0xFF3A2F5C, ice: 0xFFE4D9FF, muted: 0xFF9A8CBF, text: 0xFFF0EAFF, tile: 0xFF2A2145, edge: 0xFFB9A5F5, div: 0xFF2E2650, tile2: 0xFF332A55, accent: 0xFF9059FF },
        ThemePreset { name: "Forest", bg: 0xFF0C1A14, surface: 0xFF13281E, dock: 0xFF0F2018, border: 0xFF1F4A36, ice: 0xFFD2F5E3, muted: 0xFF7FB59A, text: 0xFFE6FBEF, tile: 0xFF0F2F22, edge: 0xFF8FE0B4, div: 0xFF1A3A2B, tile2: 0xFF1B4A35, accent: 0xFF3FD08A },
        ThemePreset { name: "Crimson", bg: 0xFF1A0E10, surface: 0xFF2B1519, dock: 0xFF221215, border: 0xFF5A2830, ice: 0xFFFFD9DD, muted: 0xFFC28A92, text: 0xFFFFEBED, tile: 0xFF3A1A20, edge: 0xFFF29AA5, div: 0xFF40202A, tile2: 0xFF4A2029, accent: 0xFFF0505F },
    ]
}

/// One editable theme color. Overrides are stored in prefs as
/// "tc_<key>" (0 = use the preset's own color).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeSlot {
    pub key: &'static str,
    pub label: &'static str,
    pub sub: &'static str,
}

pub fn theme_slots() -> Vec<ThemeSlot> {
    vec![
        ThemeSlot { key: "bg", label: "Background", sub: "Screen and page background" },
        ThemeSlot { key: "surface", label: "Panels", sub: "Menus, dialogs and cards" },
        ThemeSlot { key: "dock", label: "Dock", sub: "Bottom bar" },
        ThemeSlot { key: "border", label: "Borders", sub: "Outlines of panels" },
        ThemeSlot { key: "text", label: "Text", sub: "Main text" },
        ThemeSlot { key: "muted", label: "Muted text", sub: "Hints and subtitles" },
        ThemeSlot { key: "ice", label: "Highlights", sub: "Icons and selected items" },
        ThemeSlot { key: "tile", label: "Tiles", sub: "Bubble and tool tiles" },
        ThemeSlot { key: "tile2", label: "Tiles (second shade)", sub: "Pressed and alternate tiles" },
        ThemeSlot { key: "edge", label: "Tile outline", sub: "Outline of tiles" },
        ThemeSlot { key: "div", label: "Dividers", sub: "Lines between rows" },
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeSwatch {
    pub name: &'static str,
    pub color: i64,
}

pub fn theme_swatches() -> Vec<ThemeSwatch> {
    vec![
        ThemeSwatch { name: "Cyan", color: 0xFF3FB7E8 },
        ThemeSwatch { name: "Sky", color: 0xFF5AA9FF },
        ThemeSwatch { name: "Blue", color: 0xFF3F7DE8 },
        ThemeSwatch { name: "Indigo", color: 0xFF6B6FE8 },
        ThemeSwatch { name: "Violet", color: 0xFF9059FF },
        ThemeSwatch { name: "Magenta", color: 0xFFD14FD8 },
        ThemeSwatch { name: "Pink", color: 0xFFEC407A },
        ThemeSwatch { name: "Red", color: 0xFFF0505F },
        ThemeSwatch { name: "Orange", color: 0xFFFB8C00 },
        ThemeSwatch { name: "Amber", color: 0xFFF5C038 },
        ThemeSwatch { name: "Lime", color: 0xFF9CCC3E },
        ThemeSwatch { name: "Green", color: 0xFF3FD08A },
        ThemeSwatch { name: "Teal", color: 0xFF1FC8B4 },
        ThemeSwatch { name: "Silver", color: 0xFFB0BEC5 },
        ThemeSwatch { name: "White", color: 0xFFF2F2F2 },
    ]
}

/// Kotlin presetIndex(): the stored index coerced into range.
pub fn theme_preset_at(index: i64) -> ThemePreset {
    let all = theme_presets();
    let i = index.clamp(0, all.len() as i64 - 1);
    all[i as usize]
}

/// The preset's own color for a slot key. Unknown keys give the
/// accent, matching MainActivity.themeColorOf's else branch.
pub fn theme_preset_color(preset: ThemePreset, key: &str) -> i64 {
    match key {
        "bg" => preset.bg,
        "surface" => preset.surface,
        "dock" => preset.dock,
        "border" => preset.border,
        "text" => preset.text,
        "muted" => preset.muted,
        "ice" => preset.ice,
        "tile" => preset.tile,
        "tile2" => preset.tile2,
        "edge" => preset.edge,
        "div" => preset.div,
        _ => preset.accent,
    }
}

/// MainActivity.applyTheme's ov(): a non-zero override wins, 0 means
/// the preset's own color. The accent override is separate in Gz
/// ("theme_accent"); pass key "accent" with that value here.
pub fn theme_resolve(preset_index: i64, key: &str, override_color: i64) -> i64 {
    if override_color != 0 {
        return override_color;
    }
    theme_preset_color(theme_preset_at(preset_index), key)
}

/// MainActivity.anyCustomColors(): any slot override or a custom accent.
pub fn theme_any_custom(slot_overrides: &[i64], accent_override: i64) -> bool {
    accent_override != 0 || slot_overrides.iter().any(|&c| c != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_preset_slot_and_swatch_counts() {
        assert_eq!(theme_presets().len(), 6);
        assert_eq!(theme_slots().len(), 11);
        assert_eq!(theme_swatches().len(), 15);
        assert_eq!(theme_presets()[0].name, "Ocean");
        assert_eq!(theme_presets()[5].name, "Crimson");
        assert_eq!(theme_slots()[0].key, "bg");
        assert_eq!(theme_slots()[10].key, "div");
    }

    #[test]
    fn theme_spot_colors_carry_ff_alpha() {
        let ocean = theme_presets()[0];
        assert_eq!(ocean.bg, 0xFF0B1626);
        assert_eq!(ocean.accent, 0xFF3FB7E8);
        assert_eq!(theme_presets()[2].bg, 0xFF000000);
        assert_eq!(theme_presets()[3].accent, 0xFF9059FF);
        assert_eq!(theme_swatches()[0].color, 0xFF3FB7E8);
        assert_eq!(theme_swatches()[14].name, "White");
        // Every preset color and swatch is fully opaque, like h().
        let keys = ["bg", "surface", "dock", "border", "ice", "muted",
            "text", "tile", "edge", "div", "tile2", "accent"];
        for preset in theme_presets() {
            for key in keys {
                assert_eq!(theme_preset_color(preset, key) / 0x1000000, 0xFF);
            }
        }
    }

    #[test]
    fn theme_preset_index_is_coerced() {
        assert_eq!(theme_preset_at(0).name, "Ocean");
        assert_eq!(theme_preset_at(5).name, "Crimson");
        assert_eq!(theme_preset_at(-3).name, "Ocean");
        assert_eq!(theme_preset_at(99).name, "Crimson");
    }

    #[test]
    fn theme_override_resolve() {
        // 0 = preset color, non-zero override wins.
        assert_eq!(theme_resolve(0, "bg", 0), 0xFF0B1626);
        assert_eq!(theme_resolve(0, "bg", 0xFF123456), 0xFF123456);
        assert_eq!(theme_resolve(4, "accent", 0), 0xFF3FD08A);
        assert_eq!(theme_resolve(4, "accent", 0xFF000001), 0xFF000001);
        // Unknown slot key falls back to the preset accent.
        assert_eq!(theme_resolve(0, "nope", 0), 0xFF3FB7E8);
        assert!(!theme_any_custom(&[0, 0, 0], 0));
        assert!(theme_any_custom(&[0, 0xFF123456, 0], 0));
        assert!(theme_any_custom(&[0, 0], 0xFF123456));
    }
}
