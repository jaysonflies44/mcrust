//! Port of `net/minecraft/world/level/levelgen/densityfunction/op/IntervalSelectFunction\$SingleThresholdSampler` — C3a, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) + bytecode-checked 2026-12-30. `sampleVolume` C3b buffer path (same per-point f32 ops as
//! `sampleValue`).

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::{
    sample_volume_select, DensitySampler,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct SingleThresholdSampler {
    pub input: Rc<dyn DensitySampler>,
    pub threshold: f32,
    pub if_below: Rc<dyn DensitySampler>,
    pub if_above: Rc<dyn DensitySampler>,
}

impl SingleThresholdSampler {
    pub fn new(
        input: Rc<dyn DensitySampler>,
        threshold: f32,
        if_below: Rc<dyn DensitySampler>,
        if_above: Rc<dyn DensitySampler>,
    ) -> SingleThresholdSampler {
        SingleThresholdSampler {
            input,
            threshold,
            if_below,
            if_above,
        }
    }

    fn is_below(&self, input: f32) -> bool {
        input < self.threshold
    }
}

impl DensitySampler for SingleThresholdSampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        let input = self.input.sample_value(context, block_x, block_y, block_z);
        if self.is_below(input) {
            self.if_below
                .sample_value(context, block_x, block_y, block_z)
        } else {
            self.if_above
                .sample_value(context, block_x, block_y, block_z)
        }
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        let samplers = [self.if_below.clone(), self.if_above.clone()];
        sample_volume_select(
            context,
            output_buffer,
            volume,
            self.input.as_ref(),
            &samplers,
            |v| if self.is_below(v) { 0 } else { 1 },
        );
    }
}
