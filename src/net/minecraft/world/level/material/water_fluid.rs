//! Port of `net/minecraft/world/level/material/WaterFluid`
//! — G9, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! Exact overrides: FLOW_SCALE 0.014, getSlopeFindDistance
//! 4, getDropOff 1, getTickDelay 5, canConvertToSource =
//! GameRules.WATER_SOURCE_CONVERSION (default true; no
//! gamerule editing surface yet, so the default is the
//! value), canBeReplacedWith only from DOWN by non-water
//! (in fluid_state.rs), entityInside EXTINGUISH (no fire in
//! starter scope). animateTick (ambient sounds, bubble /
//! splash particles, mycelium drip) is deferred: no audio
//! or particle system exists yet. Same-fluid interaction
//! (water + blue_ice -> brittle_ice) is deferred: blue_ice
//! is not in the starter palette.

pub const FLOW_SCALE: f64 = 0.014;
pub const SLOPE_FIND_DISTANCE: i32 = 4;
pub const DROP_OFF: i32 = 1;
pub const TICK_DELAY: i32 = 5;
/// GameRules.WATER_SOURCE_CONVERSION default.
pub const WATER_SOURCE_CONVERSION_DEFAULT: bool = true;
