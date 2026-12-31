//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/upscale/UpscaleFunction$NearestNeighborSampler`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. `sampleVolume` C3b (fitsOnGrid delegate, else cell grid + OG upscale loop).

use std::rc::Rc;

use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct NearestNeighborSampler {
    pub input: Rc<dyn DensitySampler>,
    pub cell_size_x: i32,
    pub cell_size_y: i32,
    pub cell_size_z: i32,
}

impl NearestNeighborSampler {
    pub fn new(
        input: Rc<dyn DensitySampler>,
        cell_size_x: i32,
        cell_size_y: i32,
        cell_size_z: i32,
    ) -> NearestNeighborSampler {
        NearestNeighborSampler {
            input,
            cell_size_x,
            cell_size_y,
            cell_size_z,
        }
    }
}

impl NearestNeighborSampler {
    fn get_cell_sample_volume(&self, volume: &DensityVolume) -> DensityVolume {
        let min_cell_x = mth::floor_div(volume.min_block_x, self.cell_size_x);
        let min_cell_y = mth::floor_div(volume.min_block_y, self.cell_size_y);
        let min_cell_z = mth::floor_div(volume.min_block_z, self.cell_size_z);
        let max_cell_x = mth::floor_div(volume.max_block_x(), self.cell_size_x);
        let max_cell_y = mth::floor_div(volume.max_block_y(), self.cell_size_y);
        let max_cell_z = mth::floor_div(volume.max_block_z(), self.cell_size_z);
        DensityVolume::new_with_steps(
            max_cell_x - min_cell_x + 1,
            max_cell_y - min_cell_y + 1,
            max_cell_z - min_cell_z + 1,
            min_cell_x * self.cell_size_x,
            min_cell_y * self.cell_size_y,
            min_cell_z * self.cell_size_z,
            self.cell_size_x,
            self.cell_size_y,
            self.cell_size_z,
        )
    }

    fn upscale(
        &self,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
        cell_volume: &DensityVolume,
        cell_buffer: &DensityBuffer,
    ) {
        let first_x_in_cell = volume.min_block_x.rem_euclid(self.cell_size_x);
        let first_y_in_cell = volume.min_block_y.rem_euclid(self.cell_size_y);
        let first_z_in_cell = volume.min_block_z.rem_euclid(self.cell_size_z);
        let mut index = 0usize;
        let mut cell_x = 0;
        let mut x_in_cell = first_x_in_cell;
        for _x in 0..volume.size_x {
            let mut cell_z = 0;
            let mut z_in_cell = first_z_in_cell;
            for _z in 0..volume.size_z {
                let mut y_in_cell = first_y_in_cell;
                let mut cell_index = cell_volume.index_unchecked(cell_x, 0, cell_z) as i32;
                let mut cell_value = cell_buffer.get(cell_index as usize);
                for _y in 0..volume.size_y {
                    if y_in_cell >= self.cell_size_y {
                        let step = y_in_cell / self.cell_size_y;
                        cell_index += step;
                        y_in_cell -= step * self.cell_size_y;
                        cell_value = cell_buffer.get(cell_index as usize);
                    }
                    output_buffer.set(index, cell_value);
                    index += 1;
                    y_in_cell += volume.step_block_y;
                }
                z_in_cell += volume.step_block_z;
                if z_in_cell >= self.cell_size_z {
                    let step = z_in_cell / self.cell_size_z;
                    cell_z += step;
                    z_in_cell -= step * self.cell_size_z;
                }
            }
            x_in_cell += volume.step_block_x;
            if x_in_cell >= self.cell_size_x {
                let step = x_in_cell / self.cell_size_x;
                cell_x += step;
                x_in_cell -= step * self.cell_size_x;
            }
        }
    }
}

impl DensitySampler for NearestNeighborSampler {
    fn sample_value(
        &self,
        context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        let cell_x = mth::floor_div(block_x, self.cell_size_x);
        let cell_y = mth::floor_div(block_y, self.cell_size_y);
        let cell_z = mth::floor_div(block_z, self.cell_size_z);
        self.input.sample_value(
            context,
            cell_x * self.cell_size_x,
            cell_y * self.cell_size_y,
            cell_z * self.cell_size_z,
        )
    }

    fn sample_volume(
        &self,
        context: &SamplerContext,
        output_buffer: &mut DensityBuffer,
        volume: &DensityVolume,
    ) {
        if volume.fits_on_grid(self.cell_size_x, self.cell_size_y, self.cell_size_z) {
            self.input.sample_volume(context, output_buffer, volume);
        } else {
            let cell_volume = self.get_cell_sample_volume(volume);
            let mut cell_buffer = DensityBuffer::create_unpooled(cell_volume.size());
            self.input
                .sample_volume(context, &mut cell_buffer, &cell_volume);
            self.upscale(output_buffer, volume, &cell_volume, &cell_buffer);
        }
    }
}
