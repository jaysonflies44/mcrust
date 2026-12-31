//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler$Parameters`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__mode::Mode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Parameters {
    pub mode_x: Mode,
    pub mode_y: Mode,
    pub mode_z: Mode,
    pub cell_size_x: i32,
    pub cell_size_y: i32,
    pub cell_size_z: i32,
}

impl Parameters {
    pub fn new(
        mode_x: Mode,
        mode_y: Mode,
        mode_z: Mode,
        cell_size_x: i32,
        cell_size_y: i32,
        cell_size_z: i32,
    ) -> Parameters {
        Parameters {
            mode_x,
            mode_y,
            mode_z,
            cell_size_x,
            cell_size_y,
            cell_size_z,
        }
    }
}
