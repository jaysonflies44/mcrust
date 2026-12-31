//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/upscale/UpscaleFunction$Axis`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30. CODEC: mode + cell_size int range
//! [1, 64] (validated by the JSON loader).

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__mode::Mode;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler__axis_plan::AxisPlan;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler__coefficients::Coefficients;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Axis {
    pub mode: Mode,
    pub cell_size: i32,
}

impl Axis {
    pub fn new(mode: Mode, cell_size: i32) -> Axis {
        Axis { mode, cell_size }
    }

    pub fn plan_upsample(
        &self,
        output_min_block: i32,
        output_size: i32,
        mut output_step_blocks: i32,
    ) -> Option<AxisPlan> {
        if output_size == 1 {
            output_step_blocks = self.cell_size;
        }
        let output_max_block = output_min_block + (output_size - 1) * output_step_blocks;
        let min_vertex_aligned = mth::is_multiple_of(output_min_block, self.cell_size);
        let max_vertex_aligned = mth::is_multiple_of(output_max_block, self.cell_size);
        let cell_divides_output = mth::is_multiple_of(output_step_blocks, self.cell_size);
        if cell_divides_output && min_vertex_aligned && self.mode.exact_value_on_vertex() {
            return Some(AxisPlan::exactly_aligned(
                output_min_block,
                output_size,
                output_step_blocks,
            ));
        }
        let output_divides_cell = mth::is_multiple_of(self.cell_size, output_step_blocks);
        if !output_divides_cell {
            return None;
        }
        let min_cell = mth::floor_div(output_min_block, self.cell_size);
        let max_cell = mth::floor_div(output_max_block, self.cell_size);
        let min_sample_cell = min_cell - self.mode.samples_before();
        let max_sample_cell = max_cell
            + (self.mode.samples_after()
                - if self.mode.exact_value_on_vertex() && max_vertex_aligned {
                    1
                } else {
                    0
                })
            .max(0);
        let min_cell_block_relative = min_cell * self.cell_size - output_min_block;
        let (min_cell_output, cell_size_output) = if output_step_blocks != 1 && output_size != 1 {
            if !mth::is_multiple_of(min_cell_block_relative, output_step_blocks) {
                return None;
            }
            (
                min_cell_block_relative / output_step_blocks,
                self.cell_size / output_step_blocks,
            )
        } else {
            (min_cell_block_relative, self.cell_size)
        };
        Some(AxisPlan {
            mode: self.mode,
            exactly_aligned: false,
            cell_sample_count: max_sample_cell - min_sample_cell + 1,
            cell_sample_min_block: min_sample_cell * self.cell_size,
            cell_sample_step: self.cell_size,
            cell_output_count: max_cell - min_cell + 1,
            min_cell_output,
            cell_size: cell_size_output,
        })
    }

    pub fn modify_range(&self, input_range: Interval) -> Interval {
        Coefficients::modify_range_table(input_range, self.cell_size, self.mode)
    }
}
