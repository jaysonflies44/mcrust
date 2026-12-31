//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/DensitySampler$Bound`
//! — C3a, TESTED_PARTIAL. Decompiled via DensitySampler/RandomState$2
//! usage + bytecode-checked 2026-12-30 (record of sampler + context;
//! `sampleValue(x,y,z)` / `sampleVolume(buffer, volume)` delegate
//! with the bound context; C3b volume path).

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

#[derive(Clone)]
pub struct Bound {
    pub sampler: Rc<dyn DensitySampler>,
    pub context: SamplerContext,
}

impl Bound {
    pub fn new(sampler: Rc<dyn DensitySampler>, context: SamplerContext) -> Bound {
        Bound { sampler, context }
    }

    pub fn sample_value(&self, block_x: i32, block_y: i32, block_z: i32) -> f32 {
        self.sampler
            .sample_value(&self.context, block_x, block_y, block_z)
    }

    /// `sampleVolume(DensityBuffer, DensityVolume)` with the bound
    /// context. OG also has `sampleVolume(DensityVolume)` returning
    /// a ScopedDensityBuffer from the context pool; pooling is
    /// deferred, so `sample_volume_alloc` allocates the buffer.
    pub fn sample_volume(&self, output_buffer: &mut DensityBuffer, volume: &DensityVolume) {
        self.sampler
            .sample_volume(&self.context, output_buffer, volume);
    }

    pub fn sample_volume_alloc(&self, volume: &DensityVolume) -> DensityBuffer {
        let mut buffer = DensityBuffer::create_unpooled(volume.size());
        self.sample_volume(&mut buffer, volume);
        buffer
    }
}
