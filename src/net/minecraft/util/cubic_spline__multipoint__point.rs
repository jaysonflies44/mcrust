//! Port of `net/minecraft/util/CubicSpline$Multipoint$Point` — C3a,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. The record codec is deferred; JSON points are parsed by
//! the density-function loader into this shape's fields.

use crate::net::minecraft::util::cubic_spline::CubicSpline;

#[derive(Debug, Clone, PartialEq)]
pub struct Point<I> {
    pub location: f32,
    pub value: CubicSpline<I>,
    pub derivative: f32,
}

impl<I> Point<I> {
    pub fn new(location: f32, value: CubicSpline<I>, derivative: f32) -> Point<I> {
        Point {
            location,
            value,
            derivative,
        }
    }
}
