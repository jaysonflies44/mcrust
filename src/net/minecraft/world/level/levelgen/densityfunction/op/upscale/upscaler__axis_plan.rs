//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler$AxisPlan`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. Volume planning only; consumed by the deferred
//! sampleVolume path.

use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__mode::Mode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AxisPlan {
    pub mode: Mode,
    pub exactly_aligned: bool,
    pub cell_sample_count: i32,
    pub cell_sample_min_block: i32,
    pub cell_sample_step: i32,
    pub cell_output_count: i32,
    pub min_cell_output: i32,
    pub cell_size: i32,
}

impl AxisPlan {
    pub fn exactly_aligned(
        output_min_block: i32,
        output_size: i32,
        output_step_blocks: i32,
    ) -> AxisPlan {
        AxisPlan {
            mode: Mode::NearestNeighbor,
            exactly_aligned: true,
            cell_sample_count: output_size,
            cell_sample_min_block: output_min_block,
            cell_sample_step: output_step_blocks,
            cell_output_count: output_size,
            min_cell_output: 0,
            cell_size: 1,
        }
    }
}
