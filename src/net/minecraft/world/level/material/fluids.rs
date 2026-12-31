//! Port of `net/minecraft/world/level/material/Fluids`
//! — G9, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! Registry order EMPTY 0 / WATER 1 / LAVA 2 with the exact
//! property chains (fluid.rs `properties()`): water bucket
//! water_bucket, pickup BUCKET_FILL (sound deferred), drip
//! DRIPPING_WATER (particles deferred), explosionResistance
//! 100, drag 0.8, fogType WATER + camera-position fog
//! detection, fallDistanceMultiplier 0.0,
//! dripstoneTransferProbability 0.17578125, pathfindable;
//! lava drag 0.5, randomTicking, fall multiplier 0.5,
//! dripstone 0.05859375 — registered for exactness, physics
//! is G10 and no lava is placed in G9.

use super::fluid::Fluid;

pub const EMPTY: Fluid = Fluid::Empty;
pub const WATER: Fluid = Fluid::Water;
pub const LAVA: Fluid = Fluid::Lava;
