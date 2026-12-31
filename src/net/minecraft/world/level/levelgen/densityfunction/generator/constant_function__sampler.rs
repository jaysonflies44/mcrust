//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/ConstantFunction$Sampler`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. `sampleVolume` fills (C3b).

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sampler {
    pub value: f32,
}

impl Sampler {
    pub fn new(value: f32) -> Sampler {
        Sampler { value }
    }
}

impl DensitySampler for Sampler {
    fn sample_value(&self, _context: &SamplerContext, _x: i32, _y: i32, _z: i32) -> f32 {
        self.value
    }

    fn sample_volume(
        &self,
        _context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        _volume: &DensityVolume,
    ) {
        output_buffer.fill(self.value);
    }
}
