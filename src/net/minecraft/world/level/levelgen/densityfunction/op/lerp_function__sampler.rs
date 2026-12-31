//! Port of `net/minecraft/world/level/levelgen/densityfunction/op/LerpFunction\$Sampler` — C3a, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) + bytecode-checked 2026-12-30. `sampleVolume` C3b buffer path (same per-point f32 ops as
//! `sampleValue`).

use std::rc::Rc;

use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct Sampler {
    pub alpha: Rc<dyn DensitySampler>,
    pub first: Rc<dyn DensitySampler>,
    pub second: Rc<dyn DensitySampler>,
}

impl Sampler {
    pub fn new(
        alpha: Rc<dyn DensitySampler>,
        first: Rc<dyn DensitySampler>,
        second: Rc<dyn DensitySampler>,
    ) -> Sampler {
        Sampler {
            alpha,
            first,
            second,
        }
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
        let alpha = self.alpha.sample_value(context, block_x, block_y, block_z);
        if alpha == 0.0 {
            self.first.sample_value(context, block_x, block_y, block_z)
        } else if alpha == 1.0 {
            self.second.sample_value(context, block_x, block_y, block_z)
        } else {
            mth::lerp_f32(
                alpha,
                self.first.sample_value(context, block_x, block_y, block_z),
                self.second.sample_value(context, block_x, block_y, block_z),
            )
        }
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        let mut alpha_buffer = DensityBuffer::create_unpooled(volume.size());
        self.alpha.sample_volume(context, &mut alpha_buffer, volume);
        self.first.sample_volume(context, output_buffer, volume);
        let mut second_buffer = DensityBuffer::create_unpooled(volume.size());
        self.second
            .sample_volume(context, &mut second_buffer, volume);
        for i in 0..output_buffer.size() {
            let alpha = alpha_buffer.get(i);
            if alpha == 1.0 {
                output_buffer.set(i, second_buffer.get(i));
            } else if alpha != 0.0 {
                let value = mth::lerp_f32(alpha, output_buffer.get(i), second_buffer.get(i));
                output_buffer.set(i, value);
            }
        }
    }
}
