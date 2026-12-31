//! Port of `net/minecraft/world/level/levelgen/synth/NoiseStack$Layer`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;

pub struct Layer {
    pub noise: Box<dyn Noise>,
    pub frequency: f64,
    pub amplitude: f32,
}

impl Layer {
    pub fn new(noise: Box<dyn Noise>, frequency: f64, amplitude: f32) -> Layer {
        Layer {
            noise,
            frequency,
            amplitude,
        }
    }
}
