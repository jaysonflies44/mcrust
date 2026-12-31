//! Port of `net/minecraft/world/level/levelgen/Aquifer$FluidStatus`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.
//!
//! Record (fluidLevel, fluidType BlockState); fluidType is carried
//! as a block identifier (water/lava/air — no starter fluid block
//! definitions, BASE_GAME_SCOPE). `at(blockY)` returns the fluid
//! below fluidLevel, else AIR.

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::levelgen::noise_column::ColumnBlock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluidStatus {
    pub fluid_level: i32,
    pub fluid_type: Identifier,
}

impl FluidStatus {
    pub fn new(fluid_level: i32, fluid_type: Identifier) -> FluidStatus {
        FluidStatus {
            fluid_level,
            fluid_type,
        }
    }

    pub fn at(&self, block_y: i32) -> ColumnBlock {
        if block_y < self.fluid_level {
            if self.fluid_type.get_path() == "air" {
                ColumnBlock::Air
            } else {
                ColumnBlock::Fluid(self.fluid_type.clone())
            }
        } else {
            ColumnBlock::Air
        }
    }

    pub fn is_lava_at(&self, block_y: i32) -> bool {
        block_y < self.fluid_level && self.fluid_type.get_path() == "lava"
    }

    pub fn is_water_at(&self, block_y: i32) -> bool {
        block_y < self.fluid_level && self.fluid_type.get_path() == "water"
    }
}
