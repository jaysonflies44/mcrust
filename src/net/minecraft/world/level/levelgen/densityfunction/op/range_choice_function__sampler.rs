//! Port of `net/minecraft/world/level/levelgen/densityfunction/op/RangeChoiceFunction\$Sampler` — C3a, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) + bytecode-checked 2026-12-30. `sampleVolume` C3b buffer path (same per-point f32 ops as
//! `sampleValue`).

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::{
    sample_volume_select, DensitySampler,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct Sampler {
    pub input: Rc<dyn DensitySampler>,
    pub min_inclusive: f32,
    pub max_exclusive: f32,
    pub when_in_range: Rc<dyn DensitySampler>,
    pub when_out_of_range: Rc<dyn DensitySampler>,
}

impl Sampler {
    pub fn new(
        input: Rc<dyn DensitySampler>,
        min_inclusive: f32,
        max_exclusive: f32,
        when_in_range: Rc<dyn DensitySampler>,
        when_out_of_range: Rc<dyn DensitySampler>,
    ) -> Sampler {
        Sampler {
            input,
            min_inclusive,
            max_exclusive,
            when_in_range,
            when_out_of_range,
        }
    }

    fn is_in_range(&self, input: f32) -> bool {
        input >= self.min_inclusive && input < self.max_exclusive
    }
}

impl DensitySampler for Sampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        let input_value = self.input.sample_value(context, block_x, block_y, block_z);
        if self.is_in_range(input_value) {
            self.when_in_range
                .sample_value(context, block_x, block_y, block_z)
        } else {
            self.when_out_of_range
                .sample_value(context, block_x, block_y, block_z)
        }
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        // OG selectSampler(firstInRange) pattern (see
        // sample_volume_select); index 0 = whenInRange.
        let samplers = [self.when_in_range.clone(), self.when_out_of_range.clone()];
        sample_volume_select(
            context,
            output_buffer,
            volume,
            self.input.as_ref(),
            &samplers,
            |v| if self.is_in_range(v) { 0 } else { 1 },
        );
    }
}
