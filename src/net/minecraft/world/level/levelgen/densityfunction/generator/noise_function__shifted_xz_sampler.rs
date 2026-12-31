//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/NoiseFunction$ShiftedXzSampler`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. `sampleVolume` deferred.

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;

pub struct ShiftedXzSampler {
    pub shift_x: Rc<dyn DensitySampler>,
    pub shift_z: Rc<dyn DensitySampler>,
    pub noise: Rc<dyn Noise>,
    pub xz_scale: f64,
    pub y_scale: f64,
}

impl ShiftedXzSampler {
    pub fn new(
        shift_x: Rc<dyn DensitySampler>,
        shift_z: Rc<dyn DensitySampler>,
        noise: Rc<dyn Noise>,
        xz_scale: f64,
        y_scale: f64,
    ) -> ShiftedXzSampler {
        ShiftedXzSampler {
            shift_x,
            shift_z,
            noise,
            xz_scale,
            y_scale,
        }
    }
}

impl DensitySampler for ShiftedXzSampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        let x = block_x as f64 * self.xz_scale
            + self
                .shift_x
                .sample_value(context, block_x, block_y, block_z) as f64;
        let y = block_y as f64 * self.y_scale;
        let z = block_z as f64 * self.xz_scale
            + self
                .shift_z
                .sample_value(context, block_x, block_y, block_z) as f64;
        self.noise.get_xyz(x, y, z)
    }
}
