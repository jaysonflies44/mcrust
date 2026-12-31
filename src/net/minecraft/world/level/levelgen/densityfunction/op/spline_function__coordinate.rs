//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/SplineFunction$Coordinate`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. `apply(Unit)` returns 0.0 in OG (the real value comes
//! from the compiled SamplerCoordinate); `range()` delegates to the
//! function. CODEC deferred (JSON: the coordinate is a density
//! function).

use std::rc::Rc;

use crate::net::minecraft::util::cubic_spline__multipoint::CoordinateRange;
use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;

#[derive(Clone)]
pub struct Coordinate {
    pub function: Rc<dyn DensityFunction>,
}

impl Coordinate {
    pub fn new(function: Rc<dyn DensityFunction>) -> Coordinate {
        Coordinate { function }
    }

    pub fn apply(&self) -> f32 {
        0.0
    }

    pub fn range(&self) -> Interval {
        self.function.range()
    }
}

impl CoordinateRange for Coordinate {
    fn coordinate_range(&self) -> Interval {
        self.range()
    }
}
