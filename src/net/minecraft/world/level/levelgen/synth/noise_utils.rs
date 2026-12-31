//! Port of `net/minecraft/world/level/levelgen/synth/NoiseUtils` —
//! C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

pub fn bias_towards_extreme(noise: f64, factor: f64) -> f64 {
    noise + (std::f64::consts::PI * noise).sin() * factor / std::f64::consts::PI
}

/// `parityNoiseOctaveConfigString(sb, xo, yo, zo, byte[] p)` —
/// `String.format(Locale.ROOT, "xo=%.3f, yo=%.3f, zo=%.3f, p0=%d,
/// p255=%d", (float)xo, ...)`; Rust float formatting may differ from
/// Java's in edge rounding (documented, debug-only).
pub fn parity_noise_octave_config_string(
    sb: &mut String,
    xo: f64,
    yo: f64,
    zo: f64,
    p: &[i8; 256],
) {
    sb.push_str(&format!(
        "xo={:.3}, yo={:.3}, zo={:.3}, p0={}, p255={}",
        xo as f32, yo as f32, zo as f32, p[0], p[255]
    ));
}

/// `parityNoiseOctaveConfigString(sb, xo, yo, zo, int[] p)`
pub fn parity_noise_octave_config_string_ints(
    sb: &mut String,
    xo: f64,
    yo: f64,
    zo: f64,
    p: &[i32],
) {
    sb.push_str(&format!(
        "xo={:.3}, yo={:.3}, zo={:.3}, p0={}, p255={}",
        xo as f32, yo as f32, zo as f32, p[0], p[255]
    ));
}
