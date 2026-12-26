//! Spark/Drop FX formulas, via gzb. Pure animation math:
//! deterministic particles, easing with local easing/colour helpers
//! (standard formulas inlined, zero dependencies). Rendering stays
//! in the Android Canvas panels (SparkPanel.kt, DropsPanel.kt,
//! ChestView.kt). Particle counts are caller-capped; richness lives
//! in cached static art, not unbounded per-frame work.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub kind: u64,
}

pub fn rng_next(state: u64) -> u64 {
    state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407)
}

fn rand01(state: u64) -> (f32, u64) {
    let s = rng_next(state);
    let v = (s >> 40) as f32 / 16777216.0;
    (v, s)
}

/// Spark complete / milestone: gold sparks burst upward in a cone, then fall.
pub fn spark_burst(seed: u64, count: u64, cx: f32, cy: f32) -> Vec<Particle> {
    let mut ps = Vec::with_capacity(count as usize);
    let mut s = seed;
    for i in 0..count {
        let (r1, ns) = rand01(s);
        s = ns;
        let (r2, ns) = rand01(s);
        s = ns;
        let (r3, ns) = rand01(s);
        s = ns;
        let angle = -1.5708 + (r1 - 0.5) * 1.9;
        let speed = 90.0 + r2 * 190.0;
        ps.push(Particle {
            x: cx,
            y: cy,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed,
            life: 0.0,
            max_life: 0.7 + r3 * 0.9,
            size: 1.6 + r2 * 2.6,
            kind: i % 3,
        });
    }
    ps
}

/// Drop chest open: coins fountain up, gravity pulls them back into the chest.
pub fn coin_fountain(seed: u64, count: u64, cx: f32, cy: f32) -> Vec<Particle> {
    let mut ps = Vec::with_capacity(count as usize);
    let mut s = seed;
    for i in 0..count {
        let (r1, ns) = rand01(s);
        s = ns;
        let (r2, ns) = rand01(s);
        s = ns;
        let (r3, ns) = rand01(s);
        s = ns;
        ps.push(Particle {
            x: cx + (r1 - 0.5) * 26.0,
            y: cy,
            vx: (r2 - 0.5) * 130.0,
            vy: -(150.0 + r3 * 170.0),
            life: 0.0,
            max_life: 0.9 + r1 * 0.7,
            size: 3.0 + r2 * 3.5,
            kind: i % 2,
        });
    }
    ps
}

/// One frame step. gravity in units/s^2, drag as per-second retention factor.
pub fn step_particles(ps: &mut [Particle], dt: f32, gravity: f32, drag: f32) {
    for p in ps.iter_mut() {
        if p.life < p.max_life {
            let nvx = p.vx * drag;
            let nvy = (p.vy + gravity * dt) * drag;
            *p = Particle {
                x: p.x + nvx * dt,
                y: p.y + nvy * dt,
                vx: nvx,
                vy: nvy,
                life: p.life + dt,
                max_life: p.max_life,
                size: p.size,
                kind: p.kind,
            };
        }
    }
}

pub fn alive_count(ps: &[Particle]) -> usize {
    ps.iter().filter(|p| p.life < p.max_life).count()
}

/// Fade in fast, fade out over the last 40% of life.
pub fn particle_alpha(p: Particle) -> f32 {
    let t = p.life / p.max_life;
    if t >= 1.0 {
        return 0.0;
    }
    if t < 0.12 {
        return t / 0.12;
    }
    if t > 0.6 {
        return 1.0 - (t - 0.6) / 0.4;
    }
    1.0
}

/// Chest lid: BackOut overshoot so the lid bounces past open, then
/// settles. Standard easeOutBack (c1 = 1.70158).
pub fn ease_back_out(t: f32) -> f32 {
    let c1: f32 = 1.70158;
    let c3 = c1 + 1.0;
    let u = t - 1.0;
    1.0 + c3 * u * u * u + c1 * u * u
}

/// Standard easeOutExpo.
pub fn ease_expo_out(t: f32) -> f32 {
    if t >= 1.0 {
        return 1.0;
    }
    1.0 - 2.0f32.powf(-10.0 * t)
}

/// Fast start, soft landing; easeOutQuart, stands in for the
/// original snap easing (same substitution as gzb).
pub fn ease_snap(t: f32) -> f32 {
    let u = 1.0 - t;
    1.0 - u * u * u * u
}

pub fn chest_open_t(t: f32) -> f32 {
    ease_back_out(t)
}

/// No-drop shake: decaying sine, same shape as ChestView but tunable.
pub fn shake_angle(t: f32) -> f32 {
    -13.0 * (1.0 - t) * (t * 6.28318 * 2.5).sin()
}

/// Spark number count-up with a velvet landing.
pub fn count_up(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * ease_snap(t)
}

/// Progress bar fill animation when the panel opens or numbers change.
pub fn bar_fill(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * ease_expo_out(t)
}

/// Shimmer sweep position across the bar, 0..1 looping every 1.6 s.
pub fn shimmer_pos(elapsed_s: f32) -> f32 {
    let cyc = elapsed_s / 1.6;
    cyc - cyc.floor()
}

/// Milestone tier for spark progress: 0 normal, 1 = 50%, 2 = 75%,
/// 3 = 90%, 4 complete.
pub fn spark_tier(total: u64, target: u64) -> u64 {
    if target == 0 {
        return 0;
    }
    if total >= target {
        return 4;
    }
    let pct = total * 100 / target;
    if pct >= 90 {
        return 3;
    }
    if pct >= 75 {
        return 2;
    }
    if pct >= 50 {
        return 1;
    }
    0
}

/// Drop drought aura tier by fights since last drop:
/// 0 cyan, 1 blue (30+), 2 purple (60+), 3 gold (100+).
pub fn drought_tier(since: u64) -> u64 {
    if since >= 100 {
        return 3;
    }
    if since >= 60 {
        return 2;
    }
    if since >= 30 {
        return 1;
    }
    0
}

/// Linear-light colour lerp for glow/aura transitions. Channels are
/// linear-light floats 0..1, converted from/to sRGB bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

pub fn rgb_from_srgb_u8(r: u64, g: u64, b: u64) -> Rgb {
    Rgb {
        r: srgb_to_linear(r as f32 / 255.0),
        g: srgb_to_linear(g as f32 / 255.0),
        b: srgb_to_linear(b as f32 / 255.0),
    }
}

pub fn rgb_to_srgb_u8(c: Rgb) -> Vec<u64> {
    vec![
        (linear_to_srgb(c.r) * 255.0 + 0.5) as u64,
        (linear_to_srgb(c.g) * 255.0 + 0.5) as u64,
        (linear_to_srgb(c.b) * 255.0 + 0.5) as u64,
    ]
}

pub fn lerp_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    Rgb {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fx_burst_deterministic() {
        let a = spark_burst(42, 60, 0.0, 0.0);
        let b = spark_burst(42, 60, 0.0, 0.0);
        assert_eq!(a.len(), 60);
        assert_eq!(a[0].vx, b[0].vx);
        assert_eq!(a[0].vy, b[0].vy);
        assert!(a[0].vy < 0.0);
    }

    #[test]
    fn fx_particles_die_on_schedule() {
        let mut ps = coin_fountain(7, 40, 0.0, 0.0);
        assert_eq!(alive_count(&ps), 40);
        for _ in 0..180 {
            step_particles(&mut ps, 0.0167, 620.0, 0.995);
        }
        assert_eq!(alive_count(&ps), 0);
    }

    #[test]
    fn fx_alpha_fades() {
        let mk = |life: f32| Particle {
            x: 0.0, y: 0.0, vx: 0.0, vy: 0.0,
            life, max_life: 1.0, size: 2.0, kind: 0,
        };
        assert_eq!(particle_alpha(mk(0.0)), 0.0);
        assert_eq!(particle_alpha(mk(0.5)), 1.0);
        assert_eq!(particle_alpha(mk(1.0)), 0.0);
    }

    #[test]
    fn fx_chest_lid_overshoots() {
        assert_eq!(chest_open_t(0.0), 0.0);
        assert!(chest_open_t(1.0) > 0.99 && chest_open_t(1.0) < 1.01);
        assert!(chest_open_t(0.7) > 1.0);
    }

    #[test]
    fn fx_shake_decays_to_zero() {
        assert_eq!(shake_angle(0.0), 0.0);
        assert_eq!(shake_angle(1.0), 0.0);
    }

    #[test]
    fn fx_count_up_and_bar() {
        assert_eq!(count_up(0.0, 300.0, 0.0), 0.0);
        assert_eq!(count_up(0.0, 300.0, 1.0), 300.0);
        assert!(count_up(0.0, 300.0, 0.5) > 150.0);
        assert_eq!(bar_fill(0.0, 1.0, 1.0), 1.0);
    }

    #[test]
    fn fx_tiers() {
        assert_eq!(spark_tier(100, 300), 0);
        assert_eq!(spark_tier(150, 300), 1);
        assert_eq!(spark_tier(240, 300), 2);
        assert_eq!(spark_tier(285, 300), 3);
        assert_eq!(spark_tier(300, 300), 4);
        assert_eq!(drought_tier(10), 0);
        assert_eq!(drought_tier(45), 1);
        assert_eq!(drought_tier(80), 2);
        assert_eq!(drought_tier(150), 3);
    }

    #[test]
    fn fx_colour_lerp_endpoints() {
        let a = rgb_from_srgb_u8(63, 183, 232);
        let b = rgb_from_srgb_u8(255, 201, 60);
        let mid = rgb_to_srgb_u8(lerp_rgb(a, b, 0.5));
        assert!(mid[0] > 63 && mid[0] < 255);
        let end = rgb_to_srgb_u8(lerp_rgb(a, b, 1.0));
        assert_eq!(end, vec![255, 201, 60]);
    }
}
