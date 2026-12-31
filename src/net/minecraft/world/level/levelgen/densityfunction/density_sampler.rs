//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/DensitySampler`
//! — C3a point sampling, C3b volume sampling, TESTED_PARTIAL.
//! Decompiled individually (Vineflower 1.12.0) and bytecode-checked
//! 2026-12-30.
//!
//! `sampleVolume(context, outputBuffer, volume)` is the OG chunk
//! generation path: combinator samplers evaluate children into
//! buffers and combine elementwise (same f32 operations per point
//! as `sampleValue`, so values are identical), the upscale sampler
//! samples its input on the cell-vertex grid and fills cells via
//! `PolymorphicUpscaler::do_upscale` (OG Y/Z linear step rounding
//! `v0 + (v1-v0) * (1/cellSize) * inCell`). Samplers without a
//! volume override use `sampleVolumeNaive` exactly as OG leaf
//! samplers do (x, then z, then y loop). Buffer pooling is deferred
//! (allocations instead of DensityBufferPool; values identical).

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler__bound::Bound;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub trait DensitySampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32;

    /// `sampleVolume(SamplerContext, DensityBuffer, DensityVolume)`.
    /// Default is OG `sampleVolumeNaive`; combinator/upscale
    /// samplers override with the buffer path.
    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        let mut index = 0usize;
        for x in 0..volume.size_x {
            let block_x = volume.block_x(x);
            for z in 0..volume.size_z {
                let block_z = volume.block_z(z);
                for y in 0..volume.size_y {
                    let block_y = volume.block_y(y);
                    output_buffer.set(index, self.sample_value(context, block_x, block_y, block_z));
                    index += 1;
                }
            }
        }
    }

    /// `bind(SamplerContext)` — needs an owned sampler; provided for
    /// `Rc<dyn DensitySampler>` below.
    fn bind(self: Rc<Self>, context: SamplerContext) -> Bound
    where
        Self: Sized + 'static,
    {
        Bound::new(self, context)
    }
}

impl DensitySampler for Rc<dyn DensitySampler> {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        self.as_ref()
            .sample_value(context, block_x, block_y, block_z)
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        self.as_ref().sample_volume(context, output_buffer, volume);
    }
}

/// OG `DensitySampler.sampleVolumeNaive`: x outer, z, then y inner,
/// sequential buffer index (matches DensityVolume layout).
pub fn sample_volume_naive(
    context: &SamplerContext,
    output_buffer: &mut DensityBuffer,
    volume: &DensityVolume,
    sampler: &dyn DensitySampler,
) {
    let mut index = 0usize;
    for x in 0..volume.size_x {
        let block_x = volume.block_x(x);
        for z in 0..volume.size_z {
            let block_z = volume.block_z(z);
            for y in 0..volume.size_y {
                let block_y = volume.block_y(y);
                output_buffer.set(
                    index,
                    sampler.sample_value(context, block_x, block_y, block_z),
                );
                index += 1;
            }
        }
    }
}

/// Volume helper mirroring the OG combinator pattern: sample the
/// single input into the output buffer, then map elementwise.
pub fn sample_volume_map1(
    context: &SamplerContext,
    output_buffer: &mut DensityBuffer,
    volume: &DensityVolume,
    input: &dyn DensitySampler,
    map: impl Fn(f32) -> f32,
) {
    input.sample_volume(context, output_buffer, volume);
    for value in output_buffer.as_array_unsafe_mut() {
        *value = map(*value);
    }
}

/// Volume helper mirroring OG BinaryFunction samplers: left into
/// the output buffer, right into a scratch buffer, combine in place
/// (`outputBuffer.addTo(i, rightBuffer.get(i))` for AddSampler).
pub fn sample_volume_map2(
    context: &SamplerContext,
    output_buffer: &mut DensityBuffer,
    volume: &DensityVolume,
    left: &dyn DensitySampler,
    right: &dyn DensitySampler,
    combine: impl Fn(f32, f32) -> f32,
) {
    left.sample_volume(context, output_buffer, volume);
    let mut right_buffer = DensityBuffer::create_unpooled(volume.size());
    right.sample_volume(context, &mut right_buffer, volume);
    for (value, right_value) in output_buffer
        .as_array_unsafe_mut()
        .iter_mut()
        .zip(right_buffer.as_array_unsafe())
    {
        *value = combine(*value, *right_value);
    }
}

/// Volume helper mirroring OG RangeChoiceFunction$Sampler /
/// IntervalSelectFunction volume selection: sample the input, run
/// the first element's selected sampler into the output, then for
/// each other selection actually present sample it into a scratch
/// buffer and patch the positions that select it. Values are the
/// per-point selection exactly.
pub fn sample_volume_select(
    context: &SamplerContext,
    output_buffer: &mut DensityBuffer,
    volume: &DensityVolume,
    input: &dyn DensitySampler,
    samplers: &[Rc<dyn DensitySampler>],
    select: impl Fn(f32) -> usize,
) {
    let mut input_buffer = DensityBuffer::create_unpooled(volume.size());
    input.sample_volume(context, &mut input_buffer, volume);
    let first = select(input_buffer.get(0));
    samplers[first].sample_volume(context, output_buffer, volume);
    let mut done = vec![false; samplers.len()];
    done[first] = true;
    for i in 0..input_buffer.size() {
        let selected = select(input_buffer.get(i));
        if !done[selected] {
            done[selected] = true;
            let mut other = DensityBuffer::create_unpooled(volume.size());
            samplers[selected].sample_volume(context, &mut other, volume);
            for j in i..input_buffer.size() {
                if select(input_buffer.get(j)) == selected {
                    output_buffer.set(j, other.get(j));
                }
            }
        }
    }
}
