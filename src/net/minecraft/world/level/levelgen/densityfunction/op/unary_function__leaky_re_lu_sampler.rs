//! Port of `net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction\$LeakyReLUSampler` — C3a, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) + bytecode-checked 2026-12-30. `sampleVolume` C3b buffer path (same per-point f32 ops as
//! `sampleValue`).

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::{
    sample_volume_map1, DensitySampler,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct LeakyReLUSampler {
    pub input: Rc<dyn DensitySampler>,
    pub negative_factor: f32,
}

impl LeakyReLUSampler {
    pub fn new(input: Rc<dyn DensitySampler>, negative_factor: f32) -> LeakyReLUSampler {
        LeakyReLUSampler {
            input,
            negative_factor,
        }
    }

    pub fn apply(negative_factor: f32, input: f32) -> f32 {
        if input > 0.0 {
            input
        } else {
            input * negative_factor
        }
    }
}

impl DensitySampler for LeakyReLUSampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        LeakyReLUSampler::apply(
            self.negative_factor,
            self.input.sample_value(context, block_x, block_y, block_z),
        )
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        let negative_factor = self.negative_factor;
        sample_volume_map1(context, output_buffer, volume, self.input.as_ref(), |v| {
            LeakyReLUSampler::apply(negative_factor, v)
        });
    }
}
