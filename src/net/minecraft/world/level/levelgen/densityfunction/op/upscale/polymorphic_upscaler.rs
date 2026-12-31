//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/upscale/PolymorphicUpscaler`
//! — C3a point `upscaleValue`, C3b volume `doUpscale`, TESTED_PARTIAL.
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30. `makeMonomorphicDelegate` deferred (same arithmetic).
//! Coefficients applied X first, then Z, then Y over the sample
//! grid laid out with strides (Y=1, Z=sampleCountY, X=sampleCountZ
//! * sampleCountY); linear Y (and linear Z when Y is nearest) use
//!   the OG step form `v0 + (v1-v0) * (1/cellSize) * inCell`.

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__mode::Mode;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler__axis_plan::AxisPlan;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler::Upscaler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler__coefficients::Coefficients;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler__parameters::Parameters;

pub struct PolymorphicUpscaler {
    pub mode_x: Mode,
    pub mode_y: Mode,
    pub mode_z: Mode,
    pub sample_count_x: i32,
    pub sample_count_y: i32,
    pub sample_count_z: i32,
    pub sample_stride_y: i32,
    pub sample_stride_z: i32,
    pub sample_stride_x: i32,
    pub cell_size_x: i32,
    pub cell_size_y: i32,
    pub cell_size_z: i32,
    pub cell_size_y_inv: f32,
    pub cell_size_z_inv: f32,
    pub coefficients_x: Vec<Coefficients>,
    pub coefficients_y: Vec<Coefficients>,
    pub coefficients_z: Vec<Coefficients>,
}

impl PolymorphicUpscaler {
    pub fn new(parameters: Parameters) -> PolymorphicUpscaler {
        let sample_count_x = parameters.mode_x.sample_count();
        let sample_count_y = parameters.mode_y.sample_count();
        let sample_count_z = parameters.mode_z.sample_count();
        PolymorphicUpscaler {
            mode_x: parameters.mode_x,
            mode_y: parameters.mode_y,
            mode_z: parameters.mode_z,
            sample_count_x,
            sample_count_y,
            sample_count_z,
            sample_stride_y: 1,
            sample_stride_z: sample_count_y,
            sample_stride_x: sample_count_z * sample_count_y,
            cell_size_x: parameters.cell_size_x,
            cell_size_y: parameters.cell_size_y,
            cell_size_z: parameters.cell_size_z,
            cell_size_y_inv: 1.0 / parameters.cell_size_y as f32,
            cell_size_z_inv: 1.0 / parameters.cell_size_z as f32,
            coefficients_x: Coefficients::compute_table(parameters.cell_size_x, parameters.mode_x),
            coefficients_y: Coefficients::compute_table(parameters.cell_size_y, parameters.mode_y),
            coefficients_z: Coefficients::compute_table(parameters.cell_size_z, parameters.mode_z),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_cell(
        &self,
        output_buffer: &mut DensityBuffer,
        output_volume: &DensityVolume,
        cell_output_x: i32,
        cell_output_y: i32,
        cell_output_z: i32,
        samples: &[f32],
        scratch_samples_x: &mut [f32],
        scratch_samples_z: &mut [f32],
    ) {
        let x0 = if self.cell_size_x == 1 {
            0
        } else {
            (-cell_output_x).max(0)
        };
        let y0 = if self.cell_size_y == 1 {
            0
        } else {
            (-cell_output_y).max(0)
        };
        let z0 = if self.cell_size_z == 1 {
            0
        } else {
            (-cell_output_z).max(0)
        };
        let x1 = if self.cell_size_x == 1 {
            0
        } else {
            self.cell_size_x.min(output_volume.size_x - cell_output_x) - 1
        };
        let y1 = if self.cell_size_y == 1 {
            0
        } else {
            self.cell_size_y.min(output_volume.size_y - cell_output_y) - 1
        };
        let z1 = if self.cell_size_z == 1 {
            0
        } else {
            self.cell_size_z.min(output_volume.size_z - cell_output_z) - 1
        };
        let stride_x = output_volume.stride_x();
        let stride_z = output_volume.stride_z();
        let mut output_index = output_volume.index_unchecked(
            cell_output_x + x0,
            cell_output_y + y0,
            cell_output_z + z0,
        ) as i32;
        for x in x0..=x1 {
            let coefficients_x = self.coefficients_x[x as usize];
            #[allow(clippy::needless_range_loop)] // OG fillCell transcription
            for i in 0..self.sample_stride_x as usize {
                scratch_samples_x[i] =
                    coefficients_x.multiply(samples, i, self.sample_stride_x as usize);
            }
            self.fill_cell_zy(
                output_buffer,
                scratch_samples_x,
                scratch_samples_z,
                z0,
                z1,
                y0,
                y1,
                output_index,
                stride_z,
            );
            output_index += stride_x;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_cell_zy(
        &self,
        output_buffer: &mut DensityBuffer,
        samples: &[f32],
        scratch_samples_z: &mut [f32],
        z0: i32,
        z1: i32,
        y0: i32,
        y1: i32,
        mut output_index: i32,
        stride_z: i32,
    ) {
        if self.mode_z == Mode::InterpolateLinear && self.mode_y == Mode::NearestNeighbor {
            let v0 = samples[0];
            let v1 = samples[1];
            let value_step = (v1 - v0) * self.cell_size_z_inv;
            for z in z0..=z1 {
                scratch_samples_z[0] = v0 + value_step * z as f32;
                self.fill_cell_y(output_buffer, scratch_samples_z, y0, y1, output_index);
                output_index += stride_z;
            }
        } else {
            for z in z0..=z1 {
                let coefficients_z = self.coefficients_z[z as usize];
                #[allow(clippy::needless_range_loop)] // OG fillCellZy transcription
                for i in 0..self.sample_stride_z as usize {
                    scratch_samples_z[i] =
                        coefficients_z.multiply(samples, i, self.sample_stride_z as usize);
                }
                self.fill_cell_y(output_buffer, scratch_samples_z, y0, y1, output_index);
                output_index += stride_z;
            }
        }
    }

    fn fill_cell_y(
        &self,
        output_buffer: &mut DensityBuffer,
        samples: &[f32],
        y0: i32,
        y1: i32,
        mut output_index: i32,
    ) {
        if self.mode_y == Mode::NearestNeighbor {
            let value = samples[0];
            for _y in y0..=y1 {
                output_buffer.set(output_index as usize, value);
                output_index += 1;
            }
        } else if self.mode_y == Mode::InterpolateLinear {
            let v0 = samples[0];
            let v1 = samples[self.sample_stride_y as usize];
            let value_step = (v1 - v0) * self.cell_size_y_inv;
            for y in y0..=y1 {
                output_buffer.set(output_index as usize, v0 + value_step * y as f32);
                output_index += 1;
            }
        } else {
            for y in y0..=y1 {
                output_buffer.set(
                    output_index as usize,
                    self.coefficients_y[y as usize].multiply(
                        samples,
                        0,
                        self.sample_stride_y as usize,
                    ),
                );
                output_index += 1;
            }
        }
    }
}

impl Upscaler for PolymorphicUpscaler {
    fn do_upscale(
        &self,
        x: &AxisPlan,
        y: &AxisPlan,
        z: &AxisPlan,
        output_buffer: &mut DensityBuffer,
        output_volume: &DensityVolume,
        cell_buffer: &DensityBuffer,
        cell_volume: &DensityVolume,
    ) {
        if x.mode != self.mode_x
            || y.mode != self.mode_y
            || z.mode != self.mode_z
            || x.cell_size != self.cell_size_x
            || y.cell_size != self.cell_size_y
            || z.cell_size != self.cell_size_z
        {
            panic!("Axis plans {x:?}, {y:?}, {z:?} are not supported for this upscaler");
        }
        let mut samples = vec![
            0.0f32;
            (self.sample_count_x * self.sample_count_y * self.sample_count_z)
                as usize
        ];
        let mut scratch_samples_x = vec![0.0f32; self.sample_stride_x as usize];
        let mut scratch_samples_z = vec![0.0f32; self.sample_stride_z as usize];
        for cell_z in 0..z.cell_output_count {
            let cell_output_z = z.min_cell_output + cell_z * self.cell_size_z;
            for cell_x in 0..x.cell_output_count {
                let cell_output_x = x.min_cell_output + cell_x * self.cell_size_x;
                for sample_offset_x in 0..self.sample_count_x {
                    let sample_x = (cell_x + sample_offset_x).min(cell_volume.size_x - 1);
                    for sample_offset_z in 0..self.sample_count_z {
                        let sample_z = (cell_z + sample_offset_z).min(cell_volume.size_z - 1);
                        for sample_offset_y in 0..self.sample_count_y {
                            let sample_y = sample_offset_y.min(cell_volume.size_y - 1);
                            let sample_index = (sample_offset_x * self.sample_stride_x
                                + sample_offset_y * self.sample_stride_y
                                + sample_offset_z * self.sample_stride_z)
                                as usize;
                            samples[sample_index] = cell_buffer
                                .get(cell_volume.index_unchecked(sample_x, sample_y, sample_z));
                        }
                    }
                }
                self.fill_cell(
                    output_buffer,
                    output_volume,
                    cell_output_x,
                    y.min_cell_output,
                    cell_output_z,
                    &samples,
                    &mut scratch_samples_x,
                    &mut scratch_samples_z,
                );
                for cell_y in 1..y.cell_output_count {
                    let cell_output_y = y.min_cell_output + cell_y * self.cell_size_y;
                    let new_sample_offset_y = self.sample_count_y - 1;
                    let new_sample_y = (cell_y + new_sample_offset_y).min(cell_volume.size_y - 1);
                    for sample_offset_x in 0..self.sample_count_x {
                        let sample_x = (cell_x + sample_offset_x).min(cell_volume.size_x - 1);
                        for sample_offset_z in 0..self.sample_count_z {
                            let sample_z = (cell_z + sample_offset_z).min(cell_volume.size_z - 1);
                            let sample_column_index = sample_offset_x * self.sample_stride_x
                                + sample_offset_z * self.sample_stride_z;
                            for sample_offset_y in 1..self.sample_count_y {
                                let sample_index = (sample_column_index
                                    + sample_offset_y * self.sample_stride_y)
                                    as usize;
                                samples[sample_index - self.sample_stride_y as usize] =
                                    samples[sample_index];
                            }
                            samples[(sample_column_index
                                + new_sample_offset_y * self.sample_stride_y)
                                as usize] = cell_buffer.get(cell_volume.index_unchecked(
                                sample_x,
                                new_sample_y,
                                sample_z,
                            ));
                        }
                    }
                    self.fill_cell(
                        output_buffer,
                        output_volume,
                        cell_output_x,
                        cell_output_y,
                        cell_output_z,
                        &samples,
                        &mut scratch_samples_x,
                        &mut scratch_samples_z,
                    );
                }
            }
        }
    }

    fn upscale_value(
        &self,
        x_in_cell: i32,
        y_in_cell: i32,
        z_in_cell: i32,
        cell_samples: &[f32],
    ) -> f32 {
        if cell_samples.len()
            != (self.sample_count_x * self.sample_count_y * self.sample_count_z) as usize
        {
            panic!(
                "Buffer had wrong size: {} for {}x{}x{} samples",
                cell_samples.len(),
                self.sample_count_x,
                self.sample_count_y,
                self.sample_count_z
            );
        }
        let coefficients_x = self.coefficients_x[x_in_cell as usize];
        let mut samples_x = vec![0.0f32; self.sample_stride_x as usize];
        for (i, sample) in samples_x.iter_mut().enumerate() {
            *sample = coefficients_x.multiply(cell_samples, i, self.sample_stride_x as usize);
        }
        let coefficients_z = self.coefficients_z[z_in_cell as usize];
        let mut samples_z = vec![0.0f32; self.sample_stride_z as usize];
        for (i, sample) in samples_z.iter_mut().enumerate() {
            *sample = coefficients_z.multiply(&samples_x, i, self.sample_stride_z as usize);
        }
        self.coefficients_y[y_in_cell as usize].multiply(
            &samples_z,
            0,
            self.sample_stride_y as usize,
        )
    }
}
