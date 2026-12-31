//! Port of `net/minecraft/util/CubicSpline` — C3a, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30. Sealed interface with `Constant` / `Multipoint`
//! implementations, realised as an enum. The codec is deferred; JSON
//! splines are parsed by the density-function loader (a bare number is
//! a `Constant`, an object with `coordinate` + `points` a
//! `Multipoint`, exactly the codec's either shape). `asSampler` and
//! the anonymous `CubicSpline$1` are deferred (no BoundedFloatFunction
//! port yet); sampling goes through [`CubicSpline::sample`] with an
//! evaluator closure for coordinates.

use crate::net::minecraft::util::cubic_spline__builder::Builder;
use crate::net::minecraft::util::cubic_spline__constant::Constant;
use crate::net::minecraft::util::cubic_spline__multipoint::{CoordinateRange, Multipoint};
use crate::net::minecraft::util::interval::Interval;

#[derive(Debug, Clone, PartialEq)]
pub enum CubicSpline<I> {
    Constant(Constant),
    Multipoint(Multipoint<I>),
}

impl<I: CoordinateRange> CubicSpline<I> {
    pub fn for_each_coordinate(&self, consumer: &mut dyn FnMut(&I)) {
        match self {
            CubicSpline::Constant(_) => {}
            CubicSpline::Multipoint(multipoint) => multipoint.for_each_coordinate(consumer),
        }
    }

    pub fn map_coordinates<R: CoordinateRange>(&self, mapper: &dyn Fn(&I) -> R) -> CubicSpline<R> {
        match self {
            CubicSpline::Constant(constant) => CubicSpline::Constant(*constant),
            CubicSpline::Multipoint(multipoint) => {
                CubicSpline::Multipoint(multipoint.map_coordinates(mapper))
            }
        }
    }

    pub fn range(&self) -> Interval {
        match self {
            CubicSpline::Constant(constant) => constant.range(),
            CubicSpline::Multipoint(multipoint) => multipoint.range(),
        }
    }

    pub fn parity_string(&self) -> String {
        match self {
            CubicSpline::Constant(constant) => constant.parity_string(),
            // Multipoint.parityString needs the coordinate's toString,
            // which the payload does not carry; deferred detail.
            CubicSpline::Multipoint(multipoint) => format!(
                "Spline{{locations={:?}, derivatives={:?}}}",
                multipoint.locations, multipoint.derivatives
            ),
        }
    }

    /// `CubicSpline.sample(spline, coordinate)`; the evaluator
    /// realises `coordinate.apply(c)` for every coordinate payload.
    pub fn sample(&self, evaluator: &mut dyn FnMut(&I) -> f32) -> f32 {
        match self {
            CubicSpline::Constant(constant) => constant.value,
            CubicSpline::Multipoint(multipoint) => multipoint.sample(evaluator),
        }
    }

    pub fn constant(value: f32) -> CubicSpline<I> {
        CubicSpline::Constant(Constant::new(value))
    }

    pub fn builder(coordinate: I) -> Builder<I> {
        Builder::new(coordinate)
    }

    pub fn builder_with_transformer(
        coordinate: I,
        value_transformer: Box<dyn Fn(f32) -> f32>,
    ) -> Builder<I> {
        Builder::with_transformer(coordinate, value_transformer)
    }
}
