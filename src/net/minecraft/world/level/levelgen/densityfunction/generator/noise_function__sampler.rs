//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/NoiseFunction$Sampler`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. `sampleVolume` (addToVolume) deferred; point values
//! are identical.

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;

pub struct Sampler {
    pub noise: Rc<dyn Noise>,
    pub xz_scale: f64,
    pub y_scale: f64,
}

impl Sampler {
    pub fn new(noise: Rc<dyn Noise>, xz_scale: f64, y_scale: f64) -> Sampler {
        Sampler {
            noise,
            xz_scale,
            y_scale,
        }
    }
}

impl DensitySampler for Sampler {
    fn sample_value(
        &self,
        _context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        self.noise.get_xyz(
            block_x as f64 * self.xz_scale,
            block_y as f64 * self.y_scale,
            block_z as f64 * self.xz_scale,
        )
    }
}
