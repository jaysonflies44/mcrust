//! Port of `net/minecraft/world/level/levelgen/densityfunction/BinaryFunction\$ConstMaxSampler` — C3a, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) + bytecode-checked 2026-12-30. `sampleVolume` C3b buffer path (same per-point f32 ops as
//! `sampleValue`).

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::{
    sample_volume_map1, DensitySampler,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct ConstMaxSampler {
    pub left: Rc<dyn DensitySampler>,
    pub right: f32,
}

impl ConstMaxSampler {
    pub fn new(left: Rc<dyn DensitySampler>, right: f32) -> ConstMaxSampler {
        ConstMaxSampler { left, right }
    }
}

impl DensitySampler for ConstMaxSampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        crate::java_compat::max_f32(
            self.left.sample_value(context, block_x, block_y, block_z),
            self.right,
        )
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        let right = self.right;
        sample_volume_map1(context, output_buffer, volume, self.left.as_ref(), |v| {
            crate::java_compat::max_f32(v, right)
        });
    }
}
