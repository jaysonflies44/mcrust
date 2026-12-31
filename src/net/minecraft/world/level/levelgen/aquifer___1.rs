//! Port of `net/minecraft/world/level/levelgen/Aquifer$1` (the
//! disabled aquifer) — C3b, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) + bytecode-checked 2026-12-30:
//! `density > 0 ? SOLID : fluidRule.computeFluid(x,y,z).at(y)`,
//! never schedules fluid updates.

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::aquifer::Aquifer;
use crate::net::minecraft::world::level::levelgen::aquifer__fluid_picker::FluidPicker;
use crate::net::minecraft::world::level::levelgen::noise_column::ColumnBlock;

pub struct DisabledAquifer {
    fluid_rule: Rc<dyn FluidPicker>,
}

impl DisabledAquifer {
    pub fn new(fluid_rule: Rc<dyn FluidPicker>) -> DisabledAquifer {
        DisabledAquifer { fluid_rule }
    }
}

impl Aquifer for DisabledAquifer {
    fn compute_substance(
        &mut self,
        block_x: i32,
        block_y: i32,
        block_z: i32,
        density: f64,
    ) -> ColumnBlock {
        if density > 0.0 {
            ColumnBlock::Solid
        } else {
            self.fluid_rule
                .compute_fluid(block_x, block_y, block_z)
                .at(block_y)
        }
    }

    fn should_schedule_fluid_update(&self) -> bool {
        false
    }
}
