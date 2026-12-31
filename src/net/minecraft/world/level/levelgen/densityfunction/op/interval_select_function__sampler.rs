//! Port of `net/minecraft/world/level/levelgen/densityfunction/op/IntervalSelectFunction\$Sampler` — C3a, TESTED_PARTIAL. Decompiled individually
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
    pub thresholds: Vec<f32>,
    pub samplers: Vec<Rc<dyn DensitySampler>>,
}

impl Sampler {
    pub fn new(
        input: Rc<dyn DensitySampler>,
        thresholds: Vec<f32>,
        samplers: Vec<Rc<dyn DensitySampler>>,
    ) -> Sampler {
        Sampler {
            input,
            thresholds,
            samplers,
        }
    }

    fn select_sampler_index(&self, input: f32) -> usize {
        for (i, threshold) in self.thresholds.iter().enumerate() {
            if input < *threshold {
                return i;
            }
        }
        self.samplers.len() - 1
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
        let input = self.input.sample_value(context, block_x, block_y, block_z);
        self.samplers[self.select_sampler_index(input)]
            .sample_value(context, block_x, block_y, block_z)
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        sample_volume_select(
            context,
            output_buffer,
            volume,
            self.input.as_ref(),
            &self.samplers,
            |v| self.select_sampler_index(v),
        );
    }
}
