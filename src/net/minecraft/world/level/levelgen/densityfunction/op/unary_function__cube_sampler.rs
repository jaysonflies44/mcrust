//! Port of `net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction\$CubeSampler` — C3a, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) + bytecode-checked 2026-12-30. `sampleVolume` C3b buffer path (same per-point f32 ops as
//! `sampleValue`).

use std::rc::Rc;

use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::{
    sample_volume_map1, DensitySampler,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct CubeSampler {
    pub input: Rc<dyn DensitySampler>,
}

impl CubeSampler {
    pub fn new(input: Rc<dyn DensitySampler>) -> CubeSampler {
        CubeSampler { input }
    }
}

impl DensitySampler for CubeSampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        mth::cube(self.input.sample_value(context, block_x, block_y, block_z))
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        sample_volume_map1(context, output_buffer, volume, self.input.as_ref(), |v| {
            mth::cube(v)
        });
    }
}
