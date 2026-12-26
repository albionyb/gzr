//! Port of the pure color math from Gz ColorWheel.kt (v0.0.53):
//! hex formatting/parsing, HSV <-> ARGB conversion, and color-wheel
//! polar coordinate mapping. Colors use the same positive ARGB `i64`
//! representation as `theme.rs` (e.g. `0xFF3FB7E8`).

/// Force opaque alpha (0xFF), matching `color or 0xFF000000`.
pub fn with_opaque_alpha(color: i64) -> i64 {
    (color & 0x00FF_FFFF) | 0xFF00_0000
}

/// Format RGB as uppercase `#RRGGBB`, matching Kotlin `hexOf(c)`.
pub fn argb_to_hex(color: i64) -> String {
    format!("#{:06X}", color & 0x00FF_FFFF)
}

/// Parse `#RRGGBB` or `RRGGBB` (whitespace trimmed) into an opaque
/// ARGB `i64`, matching the TextWatcher logic in `colorDialog`.
/// Returns `None` if not exactly 6 ASCII hex digits.
pub fn parse_hex_color(input: &str) -> Option<i64> {
    let trimmed = input.trim();
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let rgb = i64::from_str_radix(hex, 16).ok()?;
    Some(0xFF00_0000 | rgb)
}

/// Convert HSV (`h` in 0..360, `s` in 0..=1, `v` in 0..=1) to opaque
/// ARGB `i64`, matching Android `Color.HSVToColor`.
pub fn hsv_to_argb(h: f32, s: f32, v: f32) -> i64 {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);

    let c = v * s;
    let sector = h / 60.0;
    let x = c * (1.0 - (sector % 2.0 - 1.0).abs());
    let m = v - c;

    let (r1, g1, b1) = if sector < 1.0 {
        (c, x, 0.0)
    } else if sector < 2.0 {
        (x, c, 0.0)
    } else if sector < 3.0 {
        (0.0, c, x)
    } else if sector < 4.0 {
        (0.0, x, c)
    } else if sector < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    let r = ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as i64;
    let g = ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as i64;
    let b = ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as i64;
    0xFF00_0000 | (r << 16) | (g << 8) | b
}

/// Convert ARGB `i64` to HSV `(h, s, v)` where `h` in `0.0..360.0`,
/// `s` in `0.0..=1.0`, `v` in `0.0..=1.0`, matching Android
/// `Color.colorToHSV`.
pub fn argb_to_hsv(color: i64) -> (f32, f32, f32) {
    let r = ((color >> 16) & 0xFF) as f32 / 255.0;
    let g = ((color >> 8) & 0xFF) as f32 / 255.0;
    let b = (color & 0xFF) as f32 / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let v = max;
    let s = if max == 0.0 { 0.0 } else { delta / max };
    let h = if delta == 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if max == g {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };

    (h, s, v)
}

/// Map a touch offset `(dx, dy)` from the center of a color wheel with
/// the given `radius` to `(hue_deg, saturation)`, matching
/// `ColorWheelView.onTouchEvent`.
pub fn wheel_polar(dx: f32, dy: f32, radius: f32) -> (f32, f32) {
    let mut deg = dy.atan2(dx).to_degrees();
    if deg < 0.0 {
        deg += 360.0;
    }
    let hue = deg.clamp(0.0, 360.0);
    let sat = if radius <= 0.0 {
        0.0
    } else {
        ((dx * dx + dy * dy).sqrt() / radius).clamp(0.0, 1.0)
    };
    (hue, sat)
}

/// Map `(hue_deg, saturation)` and wheel `radius` to knob offset
/// `(kx, ky)` from the wheel center, matching `ColorWheelView.onDraw`.
pub fn wheel_knob_offset(h: f32, s: f32, radius: f32) -> (f32, f32) {
    let rad = h.to_radians();
    let dist = s.clamp(0.0, 1.0) * radius.max(0.0);
    (rad.cos() * dist, rad.sin() * dist)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip_and_validation() {
        assert_eq!(argb_to_hex(0xFF3FB7E8), "#3FB7E8");
        assert_eq!(argb_to_hex(0x0000_000F), "#00000F");
        assert_eq!(parse_hex_color("#3fb7e8"), Some(0xFF3FB7E8));
        assert_eq!(parse_hex_color("  #FFFFFF "), Some(0xFFFFFFFF));
        assert_eq!(parse_hex_color("000000"), Some(0xFF000000));
        assert_eq!(parse_hex_color("#FFF"), None);
        assert_eq!(parse_hex_color("#GGGGGG"), None);
        assert_eq!(parse_hex_color(""), None);
        assert_eq!(parse_hex_color("1234567"), None);
    }

    #[test]
    fn hsv_primaries_and_grays() {
        assert_eq!(hsv_to_argb(0.0, 1.0, 1.0), 0xFFFF0000);
        assert_eq!(hsv_to_argb(120.0, 1.0, 1.0), 0xFF00FF00);
        assert_eq!(hsv_to_argb(240.0, 1.0, 1.0), 0xFF0000FF);
        assert_eq!(hsv_to_argb(0.0, 0.0, 0.0), 0xFF000000);
        assert_eq!(hsv_to_argb(180.0, 0.0, 1.0), 0xFFFFFFFF);
        assert_eq!(hsv_to_argb(360.0, 1.0, 1.0), 0xFFFF0000);
    }

    #[test]
    fn argb_hsv_round_trip() {
        let samples = [
            0xFF3FB7E8,
            0xFF9059FF,
            0xFFF0505F,
            0xFF3FD08A,
            0xFF0B1626,
            0xFFFFFFFF,
            0xFF000000,
        ];
        for c in samples {
            let (h, s, v) = argb_to_hsv(c);
            assert!((0.0..=360.0).contains(&h), "h out of range for {c:#X}: {h}");
            assert!((0.0..=1.0).contains(&s), "s out of range for {c:#X}: {s}");
            assert!((0.0..=1.0).contains(&v), "v out of range for {c:#X}: {v}");
            assert_eq!(hsv_to_argb(h, s, v), with_opaque_alpha(c), "{c:#X}");
        }
    }

    #[test]
    fn wheel_polar_and_knob() {
        let (h, s) = wheel_polar(100.0, 0.0, 100.0);
        assert!((h - 0.0).abs() < 0.01);
        assert!((s - 1.0).abs() < 0.01);

        let (h2, s2) = wheel_polar(0.0, -50.0, 100.0);
        assert!((h2 - 270.0).abs() < 0.01);
        assert!((s2 - 0.5).abs() < 0.01);

        let (_, s_clamped) = wheel_polar(200.0, 0.0, 100.0);
        assert!((s_clamped - 1.0).abs() < 0.001);

        let (kx, ky) = wheel_knob_offset(90.0, 0.5, 100.0);
        assert!(kx.abs() < 0.01);
        assert!((ky - 50.0).abs() < 0.01);
    }
}
