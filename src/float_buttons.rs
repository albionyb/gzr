//! Port of the pure model and layout math from Gz `FloatButtons.kt`
//! (v0.0.53) and the corresponding bounds/alpha formulas in `FloatUi.kt`.
//! Persistence (`SharedPreferences`) and Android View positioning stay
//! on the Kotlin side.

pub const FLOAT_DEFAULT_COLOR: i64 = 0xFF00_B8E6;
pub const FLOAT_DEFAULT_X: f32 = 0.9;
pub const FLOAT_DEFAULT_Y: f32 = 0.5;
pub const FLOAT_DEFAULT_SIZE_DP: i32 = 48;
pub const FLOAT_DEFAULT_ALPHA_PCT: i32 = 90;

#[derive(Clone, Debug, PartialEq)]
pub struct FloatBtn {
    pub id: i64,
    pub action: String,
    pub label: String,
    pub url: String,
    pub color: i64,
    pub icon: String,
    pub fx: f32,
    pub fy: f32,
    pub size: i32,
    pub alpha: i32,
    pub locked: bool,
}

/// Create a floating button with the defaults used in `FloatStore`.
pub fn float_btn_default(id: i64, action: &str, label: &str, url: &str) -> FloatBtn {
    FloatBtn {
        id,
        action: action.to_string(),
        label: label.to_string(),
        url: url.to_string(),
        color: FLOAT_DEFAULT_COLOR,
        icon: String::new(),
        fx: FLOAT_DEFAULT_X,
        fy: FLOAT_DEFAULT_Y,
        size: FLOAT_DEFAULT_SIZE_DP,
        alpha: FLOAT_DEFAULT_ALPHA_PCT,
        locked: false,
    }
}

/// Clamp floating button fields into valid UI ranges.
pub fn float_btn_clamp(btn: &mut FloatBtn) {
    btn.fx = btn.fx.clamp(0.0, 1.0);
    btn.fy = btn.fy.clamp(0.0, 1.0);
    btn.size = btn.size.clamp(20, 160);
    btn.alpha = btn.alpha.clamp(20, 100);
}

/// Scaled button size in dp, matching `MainActivity.floatSz`.
pub fn float_btn_scaled_size(base_size: i32, scale_pct: i32) -> i32 {
    (base_size.saturating_mul(scale_pct) / 100).clamp(20, 160)
}

/// Effective opacity in `0.0..=1.0`, matching `FloatUi.kt`.
pub fn float_btn_effective_alpha(btn_alpha: i32, global_alpha: i32, reveal: bool) -> f32 {
    if reveal {
        return 1.0;
    }
    let a = btn_alpha.clamp(0, 100) as f32 / 100.0;
    let g = global_alpha.clamp(0, 100) as f32 / 100.0;
    a * g
}

/// Convert normalized `(fx, fy)` coordinates into clamped pixel
/// coordinates inside `(container_w, container_h)` for a square button
/// of side `btn_size`, matching `FloatUi.kt`.
pub fn float_btn_pixel_pos(
    fx: f32,
    fy: f32,
    container_w: f32,
    container_h: f32,
    btn_size: f32,
) -> (f32, f32) {
    let max_x = (container_w - btn_size).max(0.0);
    let max_y = (container_h - btn_size).max(0.0);
    (fx.clamp(0.0, 1.0) * max_x, fy.clamp(0.0, 1.0) * max_y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_btn_defaults_and_clamp() {
        let mut b = float_btn_default(7, "notes", "Notes", "");
        assert_eq!(b.color, FLOAT_DEFAULT_COLOR);
        assert_eq!(b.size, 48);
        assert_eq!(b.alpha, 90);
        assert!(!b.locked);

        b.fx = 2.0;
        b.fy = -0.5;
        b.size = 500;
        b.alpha = 5;
        float_btn_clamp(&mut b);
        assert_eq!(b.fx, 1.0);
        assert_eq!(b.fy, 0.0);
        assert_eq!(b.size, 160);
        assert_eq!(b.alpha, 20);
    }

    #[test]
    fn float_btn_scale_alpha_and_pos() {
        assert_eq!(float_btn_scaled_size(48, 100), 48);
        assert_eq!(float_btn_scaled_size(48, 20), 20);
        assert_eq!(float_btn_scaled_size(100, 200), 160);

        assert!((float_btn_effective_alpha(90, 50, false) - 0.45).abs() < 0.001);
        assert!((float_btn_effective_alpha(10, 10, true) - 1.0).abs() < 0.001);

        let (x, y) = float_btn_pixel_pos(0.5, 1.2, 1000.0, 2000.0, 100.0);
        assert!((x - 450.0).abs() < 0.01);
        assert!((y - 1900.0).abs() < 0.01);
    }
}
