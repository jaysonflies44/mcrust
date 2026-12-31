//! Port of `net/minecraft/world/level/levelgen/densityfunction/BinaryFunction\$MinSampler` — C3a, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) + bytecode-checked 2026-12-30. `sampleVolume` C3b buffer path (same per-point f32 ops as
//! `sampleValue`).

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::{
    sample_volume_map2, DensitySampler,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct MinSampler {
    pub left: Rc<dyn DensitySampler>,
    pub right: Rc<dyn DensitySampler>,
    pub right_min_value: f32,
}

impl MinSampler {
    pub fn new(
        left: Rc<dyn DensitySampler>,
        right: Rc<dyn DensitySampler>,
        right_min_value: f32,
    ) -> MinSampler {
        MinSampler {
            left,
            right,
            right_min_value,
        }
    }
}

impl DensitySampler for MinSampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        let left = self.left.sample_value(context, block_x, block_y, block_z);
        if left <= self.right_min_value {
            left
        } else {
            crate::java_compat::min_f32(
                left,
                self.right.sample_value(context, block_x, block_y, block_z),
            )
        }
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        sample_volume_map2(
            context,
            output_buffer,
            volume,
            self.left.as_ref(),
            self.right.as_ref(),
            |l, r| {
                if l <= self.right_min_value {
                    l
                } else {
                    crate::java_compat::min_f32(l, r)
                }
            },
        );
    }
}
