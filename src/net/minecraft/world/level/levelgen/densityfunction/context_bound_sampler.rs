//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/ContextBoundSampler`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. `ContextKey` is realised as a static name; the C3a
//! SamplerContext has no user fields, so `getFieldOrDefault` always
//! yields the fallback (non-blended local world). `sampleVolume`
//! deferred.

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct ContextBoundSampler {
    pub key: &'static str,
    pub fallback_sampler: Rc<dyn DensitySampler>,
}

impl ContextBoundSampler {
    pub fn new(key: &'static str, fallback_sampler: Rc<dyn DensitySampler>) -> ContextBoundSampler {
        ContextBoundSampler {
            key,
            fallback_sampler,
        }
    }
}

impl DensitySampler for ContextBoundSampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        self.fallback_sampler
            .sample_value(context, block_x, block_y, block_z)
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        self.fallback_sampler
            .sample_volume(context, output_buffer, volume);
    }
}
