//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/CachingDensitySampler`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.
//!
//! OG delegates to `SamplerContext.sampleValueCached(id, ...)`: with
//! caches enabled, a single-entry last-key/value memo per cache id
//! (NaN value counts as a miss); with caches disabled, direct
//! delegation. The memo cell lives in this sampler in the port (the
//! context-owned CacheCell arena is deferred). Cache ids are
//! assigned by the compiler in OG; here each compiled cache node
//! owns its cell, so `id` is informational.
//!
//! Perf (stream D): OG `SamplerContext.sampleVolumeCached`
//! realised as a single-entry (volume, buffer) memo in this
//! sampler. Previously every `cache()` node re-evaluated its
//! whole subtree on every volume reference within a chunk
//! (the overworld graph has 32 cache nodes, several referenced
//! many times); a hit copies the exact f32 buffer, so values
//! are bit-identical. A different volume (next chunk, quart
//! biome volume, aquifer surface volume) misses and replaces
//! the entry, exactly as OG's per-context cache cell does when
//! the volume changes.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct CachingDensitySampler {
    pub id: i32,
    pub input: Rc<dyn DensitySampler>,
    /// Domain axes of the cached function (ALL_AXES when
    /// unknown, e.g. direct construction in tests).
    axes: i32,
    cached_key: Cell<Option<(i32, i32, i32)>>,
    cached_value: Cell<f32>,
    cached_volume: RefCell<Option<(DensityVolume, DensityBuffer)>>,
}

impl CachingDensitySampler {
    pub fn new(input: Rc<dyn DensitySampler>) -> CachingDensitySampler {
        CachingDensitySampler::with_id(-1, input)
    }

    pub fn with_id(id: i32, input: Rc<dyn DensitySampler>) -> CachingDensitySampler {
        CachingDensitySampler::with_axes(id, input, 7)
    }

    pub fn with_axes(id: i32, input: Rc<dyn DensitySampler>, axes: i32) -> CachingDensitySampler {
        CachingDensitySampler {
            id,
            input,
            axes,
            cached_key: Cell::new(None),
            cached_value: Cell::new(f32::NAN),
            cached_volume: RefCell::new(None),
        }
    }
}

impl DensitySampler for CachingDensitySampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        if !context.caches_enabled() {
            return self.input.sample_value(context, block_x, block_y, block_z);
        }
        let key = (block_x, block_y, block_z);
        let value = self.cached_value.get();
        if self.cached_key.get() == Some(key) && !value.is_nan() {
            return value;
        }
        let value = self.input.sample_value(context, block_x, block_y, block_z);
        self.cached_key.set(Some(key));
        self.cached_value.set(value);
        value
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        // OG SamplerContext.sampleVolumeCached: hit = exact
        // buffer copy; miss = evaluate + retain a copy.
        if !context.caches_enabled() {
            self.input.sample_volume(context, output_buffer, volume);
            return;
        }
        {
            let cached = self.cached_volume.borrow();
            if let Some((cached_volume, buffer)) = cached.as_ref() {
                if cached_volume == volume && buffer.size() == output_buffer.size() {
                    output_buffer.copy_from(buffer);
                    return;
                }
            }
        }
        self.sample_volume_sliced(context, output_buffer, volume);
        let mut retained = DensityBuffer::create_unpooled(output_buffer.size());
        retained.copy_from(output_buffer);
        *self.cached_volume.borrow_mut() = Some((*volume, retained));
    }
}

impl CachingDensitySampler {
    /// SLICE_UNIFORM_AXES: sample the sliced sub-volume and
    /// broadcast along uniform axes.
    fn sample_volume_sliced(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        let uniform_x = self.axes & 1 == 0 && volume.size_x > 1;
        let uniform_y = self.axes & 2 == 0 && volume.size_y > 1;
        let uniform_z = self.axes & 4 == 0 && volume.size_z > 1;
        if !uniform_x && !uniform_y && !uniform_z {
            self.input.sample_volume(context, output_buffer, volume);
            return;
        }
        let sliced = DensityVolume::new_with_steps(
            if uniform_x { 1 } else { volume.size_x },
            if uniform_y { 1 } else { volume.size_y },
            if uniform_z { 1 } else { volume.size_z },
            volume.min_block_x,
            volume.min_block_y,
            volume.min_block_z,
            volume.step_block_x,
            volume.step_block_y,
            volume.step_block_z,
        );
        let mut slice_buffer = DensityBuffer::create_unpooled(sliced.size());
        self.input
            .sample_volume(context, &mut slice_buffer, &sliced);
        let out = output_buffer.as_array_unsafe_mut();
        for x in 0..volume.size_x {
            let sx = if uniform_x { 0 } else { x };
            for z in 0..volume.size_z {
                let sz = if uniform_z { 0 } else { z };
                if uniform_y {
                    let value = slice_buffer.get(sliced.index_unchecked(sx, 0, sz));
                    let start = volume.index_unchecked(x, 0, z);
                    out[start..start + volume.size_y as usize].fill(value);
                } else {
                    for y in 0..volume.size_y {
                        out[volume.index_unchecked(x, y, z)] =
                            slice_buffer.get(sliced.index_unchecked(sx, y, sz));
                    }
                }
            }
        }
    }
}
