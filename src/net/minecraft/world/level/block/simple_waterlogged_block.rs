//! Port of
//! `net/minecraft/world/level/block/SimpleWaterloggedBlock`
//! — G9, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! Implemented by oak_leaves in the starter set (glass is a
//! HalfTransparentBlock and is NOT waterloggable). Rules:
//! canPlaceLiquid only water source; placeLiquid sets
//! waterlogged=true + schedules the fluid tick, only when
//! not already waterlogged; pickup sets waterlogged=false
//! and returns a water bucket; placement into a water
//! source starts waterlogged. Wired in flowing_fluid.rs
//! spreadTo, bucket interaction, and block placement.

use crate::net::minecraft::world::level::material::fluid::Fluid;
use crate::net::minecraft::world::level::material::fluid_state::FluidState;

pub fn can_place_liquid(fluid_state: FluidState) -> bool {
    fluid_state.is_source_of_type(Fluid::Water)
}
