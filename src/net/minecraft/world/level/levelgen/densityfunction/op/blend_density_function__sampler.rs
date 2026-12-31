//! Port of `net/minecraft/world/level/levelgen/densityfunction/op/BlendDensityFunction\$Sampler` — C3a, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) + bytecode-checked 2026-12-30. `sampleVolume` C3b buffer path (same per-point f32 ops as
//! `sampleValue`).

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct Sampler {
    pub input: Rc<dyn DensitySampler>,
}

impl Sampler {
    pub fn new(input: Rc<dyn DensitySampler>) -> Sampler {
        Sampler { input }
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
        // OG: blender = context.getField(Blender.CONTEXT_KEY);
        // blender != null && !blender.isEmpty() ? blender.blendDensity(..) : input.
        // No blender field exists in a non-blended local world (C3a
        // SamplerContext subset), so this is the identity.
        self.input.sample_value(context, block_x, block_y, block_z)
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        // Non-blended local world: identity, as in sample_value.
        self.input.sample_volume(context, output_buffer, volume);
    }
}
