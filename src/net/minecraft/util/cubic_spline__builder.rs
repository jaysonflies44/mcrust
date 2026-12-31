//! Port of `net/minecraft/util/CubicSpline$Builder` — C3a,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

use crate::net::minecraft::util::cubic_spline::CubicSpline;
use crate::net::minecraft::util::cubic_spline__constant::Constant;
use crate::net::minecraft::util::cubic_spline__multipoint::{CoordinateRange, Multipoint};

pub struct Builder<I> {
    coordinate: I,
    value_transformer: Box<dyn Fn(f32) -> f32>,
    locations: Vec<f32>,
    values: Vec<CubicSpline<I>>,
    derivatives: Vec<f32>,
}

impl<I: CoordinateRange> Builder<I> {
    pub(crate) fn new(coordinate: I) -> Builder<I> {
        Builder::with_transformer(coordinate, Box::new(|value| value))
    }

    pub(crate) fn with_transformer(
        coordinate: I,
        value_transformer: Box<dyn Fn(f32) -> f32>,
    ) -> Builder<I> {
        Builder {
            coordinate,
            value_transformer,
            locations: Vec::new(),
            values: Vec::new(),
            derivatives: Vec::new(),
        }
    }

    /// `addPoint(location, value)`
    pub fn add_point(&mut self, location: f32, value: f32) -> &mut Self {
        let transformed = (self.value_transformer)(value);
        self.add_point_spline(
            location,
            CubicSpline::Constant(Constant::new(transformed)),
            0.0,
        )
    }

    /// `addPoint(location, value, derivative)`
    pub fn add_point_with_derivative(
        &mut self,
        location: f32,
        value: f32,
        derivative: f32,
    ) -> &mut Self {
        let transformed = (self.value_transformer)(value);
        self.add_point_spline(
            location,
            CubicSpline::Constant(Constant::new(transformed)),
            derivative,
        )
    }

    /// `addPoint(location, sampler)`
    pub fn add_point_sampler(&mut self, location: f32, sampler: CubicSpline<I>) -> &mut Self {
        self.add_point_spline(location, sampler, 0.0)
    }

    fn add_point_spline(
        &mut self,
        location: f32,
        sampler: CubicSpline<I>,
        derivative: f32,
    ) -> &mut Self {
        if !self.locations.is_empty() && location <= *self.locations.last().expect("non-empty") {
            panic!("IllegalArgumentException: Please register points in ascending order");
        }
        self.locations.push(location);
        self.values.push(sampler);
        self.derivatives.push(derivative);
        self
    }

    pub fn build(self) -> CubicSpline<I> {
        if self.locations.is_empty() {
            panic!("IllegalStateException: No elements added");
        }
        CubicSpline::Multipoint(Multipoint::new(
            self.coordinate,
            self.locations,
            self.values,
            self.derivatives,
        ))
    }
}
