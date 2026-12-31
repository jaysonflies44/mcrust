//! Port of `net/minecraft/util/CubicSpline$Constant` — C3a,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

use crate::net::minecraft::util::interval::Interval;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constant {
    pub value: f32,
}

impl Constant {
    pub fn new(value: f32) -> Constant {
        Constant { value }
    }

    pub fn parity_string(&self) -> String {
        format!("k={:.3}", self.value)
    }

    pub fn range(&self) -> Interval {
        Interval::of_exact(self.value)
    }
    // forEachCoordinate: no-op (no coordinates).
    // mapCoordinates: returns itself (realised in CubicSpline::map_coordinates).
}
