//! Port of `...components.AbstractOptionSliderButton`
//! (G2 subset) — TESTED_PARTIAL. OptionInstance slider
//! binding; OG delayed apply (600 ms) for renderDistance/
//! simulationDistance/biomeBlendRadius is folded into
//! apply-on-drag + save-on-release (stated deviation).

pub const DELAYED_APPLY_MS: u64 = 600;
