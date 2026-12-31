//! Port of `net/minecraft/world/level/levelgen/densityfunction/op/RangeChoiceFunction\$ConstSampler` — C3a, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) + bytecode-checked 2026-12-30. `sampleVolume` C3b buffer path (same per-point f32 ops as
//! `sampleValue`).

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::{
    sample_volume_map1, DensitySampler,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct ConstSampler {
    pub input: Rc<dyn DensitySampler>,
    pub min_inclusive: f32,
    pub max_exclusive: f32,
    pub when_in_range: f32,
    pub when_out_of_range: f32,
}

impl ConstSampler {
    pub fn new(
        input: Rc<dyn DensitySampler>,
        min_inclusive: f32,
        max_exclusive: f32,
        when_in_range: f32,
        when_out_of_range: f32,
    ) -> ConstSampler {
        ConstSampler {
            input,
            min_inclusive,
            max_exclusive,
            when_in_range,
            when_out_of_range,
        }
    }

    fn choose(&self, input: f32) -> f32 {
        if input >= self.min_inclusive && input < self.max_exclusive {
            self.when_in_range
        } else {
            self.when_out_of_range
        }
    }
}

impl DensitySampler for ConstSampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        self.choose(self.input.sample_value(context, block_x, block_y, block_z))
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        sample_volume_map1(context, output_buffer, volume, self.input.as_ref(), |v| {
            self.choose(v)
        });
    }
}
