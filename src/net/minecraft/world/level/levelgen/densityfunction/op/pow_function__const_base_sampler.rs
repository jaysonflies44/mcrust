//! Port of `net/minecraft/world/level/levelgen/densityfunction/op/PowFunction\$ConstBaseSampler` — C3a, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) + bytecode-checked 2026-12-30. `sampleVolume` C3b buffer path (same per-point f32 ops as
//! `sampleValue`).

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::{
    sample_volume_map1, DensitySampler,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct ConstBaseSampler {
    pub base: f32,
    pub exponent: Rc<dyn DensitySampler>,
}

impl ConstBaseSampler {
    pub fn new(base: f32, exponent: Rc<dyn DensitySampler>) -> ConstBaseSampler {
        ConstBaseSampler { base, exponent }
    }
}

impl DensitySampler for ConstBaseSampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        (self.base as f64).powf(
            self.exponent
                .sample_value(context, block_x, block_y, block_z) as f64,
        ) as f32
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        let base = self.base;
        sample_volume_map1(
            context,
            output_buffer,
            volume,
            self.exponent.as_ref(),
            |v| (base as f64).powf(v as f64) as f32,
        );
    }
}
