//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/DensityFunction$Axes`
//! — C3a, TESTED_PARTIAL. A type-use annotation in Java; realised as
//! the `i32` bitmask type used by `domainAxes()` (AXIS_X=1,
//! AXIS_Y=2, AXIS_Z=4 on DensityFunction).

pub type Axes = i32;
