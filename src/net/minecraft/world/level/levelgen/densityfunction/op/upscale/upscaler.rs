//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler`
//! — C3a point `upscaleValue`, C3b volume `doUpscale`, TESTED_PARTIAL.
//! Decompiled individually + bytecode-checked 2026-12-30.
//!
//! The static `upscale(cache, x, y, z, ...)` resolves an upscaler
//! for the axis plans' modes/cell sizes from `Upscaler$Cache`; the
//! port constructs a `PolymorphicUpscaler` for the plan parameters
//! directly (cache/delegate monomorphisation deferred — same
//! arithmetic). The OG volume path interpolates linear Y (and Z
//! when Y is nearest) as `v0 + (v1-v0) * (1/cellSize) * inCell`,
//! which can differ in last-bit rounding from the point
//! coefficient multiply; terrain fill uses this volume rounding,
//! exactly as OG chunk generation does.

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::polymorphic_upscaler::PolymorphicUpscaler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler__axis_plan::AxisPlan;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler__parameters::Parameters;

pub trait Upscaler {
    #[allow(clippy::too_many_arguments)] // OG Upscaler shape
    fn do_upscale(
        &self,
        x: &AxisPlan,
        y: &AxisPlan,
        z: &AxisPlan,
        output_buffer: &mut DensityBuffer,
        output_volume: &DensityVolume,
        cell_buffer: &DensityBuffer,
        cell_volume: &DensityVolume,
    );

    fn upscale_value(
        &self,
        x_in_cell: i32,
        y_in_cell: i32,
        z_in_cell: i32,
        cell_samples: &[f32],
    ) -> f32;
}

/// OG static `Upscaler.upscale(Cache, AxisPlan, AxisPlan, AxisPlan,
/// DensityBuffer, DensityVolume, DensityBuffer, DensityVolume)`.
#[allow(clippy::too_many_arguments)]
pub fn upscale(
    x: &AxisPlan,
    y: &AxisPlan,
    z: &AxisPlan,
    output_buffer: &mut DensityBuffer,
    output_volume: &DensityVolume,
    cell_buffer: &DensityBuffer,
    cell_volume: &DensityVolume,
) {
    let upscaler = PolymorphicUpscaler::new(Parameters::new(
        x.mode,
        y.mode,
        z.mode,
        x.cell_size,
        y.cell_size,
        z.cell_size,
    ));
    upscaler.do_upscale(
        x,
        y,
        z,
        output_buffer,
        output_volume,
        cell_buffer,
        cell_volume,
    );
}
