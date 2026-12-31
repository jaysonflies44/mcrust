//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/ShiftNoiseFunction$ShiftB$1`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. `sampleVolume` (transposed addToVolume) deferred;
//! point value: `noise.get(blockZ * 0.25, blockX * 0.25, 0.0) * 4`.

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;

pub struct ShiftBSampler {
    pub noise: Rc<dyn Noise>,
}

impl ShiftBSampler {
    pub fn new(noise: Rc<dyn Noise>) -> ShiftBSampler {
        ShiftBSampler { noise }
    }
}

impl DensitySampler for ShiftBSampler {
    fn sample_value(
        &self,
        _context: &SamplerContext,
        block_x: i32,
        _block_y: i32,
        block_z: i32,
    ) -> f32 {
        self.noise
            .get_xyz(block_z as f64 * 0.25, block_x as f64 * 0.25, 0.0)
            * 4.0
    }
}
