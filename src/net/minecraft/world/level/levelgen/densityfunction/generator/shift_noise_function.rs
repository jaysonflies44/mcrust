//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/ShiftNoiseFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. Interface realised as constants + the shared range
//! computation; `Holder<NormalNoise>` adaptation as in NoiseFunction.

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;

pub const COORDINATE_FACTOR: f64 = 0.25;
pub const VALUE_FACTOR: f32 = 4.0;

pub fn range(offset_noise: &NormalNoise) -> Interval {
    Interval::mul(offset_noise.range(), Interval::of_exact(VALUE_FACTOR))
}
