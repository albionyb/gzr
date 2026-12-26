//! gzr — Rust port of the Gz Browser core logic.
//!
//! Experiment only: this is not a browser and not a replacement for Gz.
//! No WebView, no Android UI, no network. Only the pure logic that does
//! not touch Android APIs, mirroring the earlier Blood experiment (gzb)
//! module by module, plus a small CLI in `main.rs`. Gz itself is
//! untouched. Persistence, clock and id minting are passed in as
//! parameters, like in gzb.

pub mod adblock;
pub mod bmicons;
pub mod color;
pub mod downloads;
pub mod float_buttons;
pub mod fx;
pub mod gestures;
pub mod groups;
pub mod jni;
pub mod l10n;
pub mod l10n_data;
pub mod library;
pub mod search;
pub mod text;
pub mod theme;
pub mod urlgate;

/// Deterministic generator for the property/fuzz tests, replacing
/// Blood's `std.Tape`. Same LCG constants as `fx::rng_next`; no
/// external crate.
#[cfg(test)]
pub(crate) struct Tape {
    state: u64,
}

#[cfg(test)]
impl Tape {
    pub(crate) fn new(seed: u64) -> Self {
        Tape { state: seed ^ 0x9E3779B97F4A7C15 }
    }

    /// Uniform-ish value in `0..n` (n must be > 0).
    pub(crate) fn pick(&mut self, n: u64) -> u64 {
        self.state = crate::fx::rng_next(self.state);
        (self.state >> 33) % n
    }
}
