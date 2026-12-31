//! Port of `net/minecraft/world/level/levelgen/Aquifer` — C3b,
//! TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30.
//!
//! `computeSubstance(x, y, z, density)`: SOLID marker when the
//! density (plus aquifer barrier pressure) is positive, else the
//! fluid/air for the position. `createDisabled` is the OG fallback
//! used when the settings have no aquifer config (or the debug
//! flag disables aquifers); overworld settings carry a config, so
//! NoiseChunk uses `Aquifer$NoiseBasedAquifer` exactly as OG.

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::aquifer___1::DisabledAquifer;
use crate::net::minecraft::world::level::levelgen::aquifer__fluid_picker::FluidPicker;
use crate::net::minecraft::world::level::levelgen::noise_column::ColumnBlock;

pub trait Aquifer {
    fn compute_substance(
        &mut self,
        block_x: i32,
        block_y: i32,
        block_z: i32,
        density: f64,
    ) -> ColumnBlock;

    fn should_schedule_fluid_update(&self) -> bool;
}

/// `Aquifer.createDisabled(FluidPicker)`.
pub fn create_disabled(fluid_rule: Rc<dyn FluidPicker>) -> Box<dyn Aquifer> {
    Box::new(DisabledAquifer::new(fluid_rule))
}
