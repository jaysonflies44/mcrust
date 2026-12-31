//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/upscale/UpscaleFunction$Sampler`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30. `sampleVolume` deferred; point
//! `sampleValue` exact (vertex shortcut, then the cell-vertex sample
//! grid through PolymorphicUpscaler::upscale_value). The OG
//! Upscaler$Cache is realised by constructing the PolymorphicUpscaler
//! at compile time (value-identical).

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::polymorphic_upscaler::PolymorphicUpscaler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__axis::Axis;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler::{
    self, Upscaler,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler__axis_plan::AxisPlan;

pub struct Sampler {
    pub input: Rc<dyn DensitySampler>,
    pub value_upscaler: PolymorphicUpscaler,
    pub x: Axis,
    pub y: Axis,
    pub z: Axis,
}

impl Sampler {
    pub fn new(
        input: Rc<dyn DensitySampler>,
        value_upscaler: PolymorphicUpscaler,
        x: Axis,
        y: Axis,
        z: Axis,
    ) -> Sampler {
        Sampler {
            input,
            value_upscaler,
            x,
            y,
            z,
        }
    }
}

impl Sampler {
    fn sample_and_upscale_fallback(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        let block_volume = DensityVolume::new(
            (volume.size_x - 1) * volume.step_block_x + 1,
            (volume.size_y - 1) * volume.step_block_y + 1,
            (volume.size_z - 1) * volume.step_block_z + 1,
            volume.min_block_x,
            volume.min_block_y,
            volume.min_block_z,
        );
        let mut block_buffer = DensityBuffer::create_unpooled(block_volume.size());
        self.sample_and_upscale(
            context,
            &mut block_buffer,
            &block_volume,
            &self
                .x
                .plan_upsample(block_volume.min_block_x, block_volume.size_x, 1)
                .expect("fallback x plan"),
            &self
                .y
                .plan_upsample(block_volume.min_block_y, block_volume.size_y, 1)
                .expect("fallback y plan"),
            &self
                .z
                .plan_upsample(block_volume.min_block_z, block_volume.size_z, 1)
                .expect("fallback z plan"),
        );
        for x in 0..volume.size_x {
            for z in 0..volume.size_z {
                for y in 0..volume.size_y {
                    let value = block_buffer.get(block_volume.index_unchecked(
                        x * volume.step_block_x,
                        y * volume.step_block_y,
                        z * volume.step_block_z,
                    ));
                    output_buffer.set(volume.index_unchecked(x, y, z), value);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn sample_and_upscale(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
        x: &AxisPlan,
        y: &AxisPlan,
        z: &AxisPlan,
    ) {
        if x.exactly_aligned && y.exactly_aligned && z.exactly_aligned {
            self.input.sample_volume(context, output_buffer, volume);
        } else {
            let cell_volume = DensityVolume::new_with_steps(
                x.cell_sample_count,
                y.cell_sample_count,
                z.cell_sample_count,
                x.cell_sample_min_block,
                y.cell_sample_min_block,
                z.cell_sample_min_block,
                x.cell_sample_step,
                y.cell_sample_step,
                z.cell_sample_step,
            );
            let mut cell_buffer = DensityBuffer::create_unpooled(cell_volume.size());
            self.input
                .sample_volume(context, &mut cell_buffer, &cell_volume);
            upscaler::upscale(x, y, z, output_buffer, volume, &cell_buffer, &cell_volume);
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
        let x_in_cell = block_x.rem_euclid(self.x.cell_size);
        let y_in_cell = block_y.rem_euclid(self.y.cell_size);
        let z_in_cell = block_z.rem_euclid(self.z.cell_size);
        if x_in_cell == 0
            && self.x.mode.exact_value_on_vertex()
            && y_in_cell == 0
            && self.y.mode.exact_value_on_vertex()
            && z_in_cell == 0
            && self.z.mode.exact_value_on_vertex()
        {
            return self.input.sample_value(context, block_x, block_y, block_z);
        }
        let sample_count_x = self.x.mode.sample_count();
        let sample_count_y = self.y.mode.sample_count();
        let sample_count_z = self.z.mode.sample_count();
        let min_block_x = block_x - x_in_cell - self.x.mode.samples_before() * self.x.cell_size;
        let min_block_y = block_y - y_in_cell - self.y.mode.samples_before() * self.y.cell_size;
        let min_block_z = block_z - z_in_cell - self.z.mode.samples_before() * self.z.cell_size;
        // Sample grid layout matches DensityVolume indexing
        // (index = x*strideX + z*strideZ + y, strideY=1,
        // strideZ=sampleCountY, strideX=sampleCountZ*sampleCountY).
        let mut samples = vec![0.0f32; (sample_count_x * sample_count_y * sample_count_z) as usize];
        for sx in 0..sample_count_x {
            for sz in 0..sample_count_z {
                for sy in 0..sample_count_y {
                    let index =
                        (sx * sample_count_z * sample_count_y + sz * sample_count_y + sy) as usize;
                    samples[index] = self.input.sample_value(
                        context,
                        min_block_x + sx * self.x.cell_size,
                        min_block_y + sy * self.y.cell_size,
                        min_block_z + sz * self.z.cell_size,
                    );
                }
            }
        }
        self.value_upscaler
            .upscale_value(x_in_cell, y_in_cell, z_in_cell, &samples)
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        let x = self
            .x
            .plan_upsample(volume.min_block_x, volume.size_x, volume.step_block_x);
        let y = self
            .y
            .plan_upsample(volume.min_block_y, volume.size_y, volume.step_block_y);
        let z = self
            .z
            .plan_upsample(volume.min_block_z, volume.size_z, volume.step_block_z);
        match (x, y, z) {
            (Some(x), Some(y), Some(z)) => {
                self.sample_and_upscale(context, output_buffer, volume, &x, &y, &z);
            }
            _ => self.sample_and_upscale_fallback(context, output_buffer, volume),
        }
    }
}
