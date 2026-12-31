//! Port of `net/minecraft/world/level/levelgen/Aquifer$FluidPicker`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use crate::net::minecraft::world::level::levelgen::aquifer__fluid_status::FluidStatus;

pub trait FluidPicker {
    fn compute_fluid(&self, block_x: i32, block_y: i32, block_z: i32) -> FluidStatus;
}
