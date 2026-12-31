//! Port of `net/minecraft/util/CubicSpline$Multipoint` — C3a,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. The record codec is deferred; the density-function
//! loader builds multipoints from JSON `coordinate` + `points`.
//!
//! Adaptation: Java's `I extends BoundedFloatFunction<C>` coordinate
//! is a payload `I` plus an evaluator closure supplied at sample time
//! (`CubicSpline::sample`), and `range()` needs the coordinate's
//! interval via the [`CoordinateRange`] trait (Java:
//! `coordinate.range()`).

use crate::net::minecraft::util::cubic_spline::CubicSpline;
use crate::net::minecraft::util::cubic_spline__multipoint__point::Point;
use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::util::mth;

/// Java `BoundedFloatFunction.range()` for a spline coordinate.
pub trait CoordinateRange {
    fn coordinate_range(&self) -> Interval;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Multipoint<I> {
    pub coordinate: I,
    pub locations: Vec<f32>,
    pub values: Vec<CubicSpline<I>>,
    pub derivatives: Vec<f32>,
}

impl<I: CoordinateRange> Multipoint<I> {
    pub fn new(
        coordinate: I,
        locations: Vec<f32>,
        values: Vec<CubicSpline<I>>,
        derivatives: Vec<f32>,
    ) -> Multipoint<I> {
        Multipoint::validate_sizes(&locations, &values, &derivatives);
        Multipoint {
            coordinate,
            locations,
            values,
            derivatives,
        }
    }

    fn validate_sizes(locations: &[f32], values: &[CubicSpline<I>], derivatives: &[f32]) {
        if locations.len() != values.len() || locations.len() != derivatives.len() {
            panic!(
                "IllegalArgumentException: All lengths must be equal, got: {} {} {}",
                locations.len(),
                values.len(),
                derivatives.len()
            );
        }
        if locations.is_empty() {
            panic!("IllegalArgumentException: Cannot create a multipoint spline with no points");
        }
    }

    pub fn range(&self) -> Interval {
        let last_index = self.locations.len() - 1;
        let mut min_value = f32::INFINITY;
        let mut max_value = f32::NEG_INFINITY;
        let input_range = self.coordinate.coordinate_range();
        if input_range.is_nai() {
            return input_range;
        }
        if input_range.min() < self.locations[0] {
            let first_range = self.values.first().expect("non-empty").range();
            let edge1 = Multipoint::<I>::linear_extend(
                input_range.min(),
                &self.locations,
                first_range.min(),
                &self.derivatives,
                0,
            );
            let edge2 = Multipoint::<I>::linear_extend(
                input_range.min(),
                &self.locations,
                first_range.max(),
                &self.derivatives,
                0,
            );
            min_value = min_value.min(edge1.min(edge2));
            max_value = max_value.max(edge1.max(edge2));
        }
        if input_range.max() > self.locations[last_index] {
            let last_range = self.values[last_index].range();
            let edge1 = Multipoint::<I>::linear_extend(
                input_range.max(),
                &self.locations,
                last_range.min(),
                &self.derivatives,
                last_index,
            );
            let edge2 = Multipoint::<I>::linear_extend(
                input_range.max(),
                &self.locations,
                last_range.max(),
                &self.derivatives,
                last_index,
            );
            min_value = min_value.min(edge1.min(edge2));
            max_value = max_value.max(edge1.max(edge2));
        }
        let value_ranges: Vec<Interval> = self.values.iter().map(|v| v.range()).collect();
        for range in &value_ranges {
            min_value = min_value.min(range.min());
            max_value = max_value.max(range.max());
        }
        for i in 0..last_index {
            let x1 = self.locations[i];
            let x2 = self.locations[i + 1];
            let x_diff = x2 - x1;
            let range1 = value_ranges[i];
            let range2 = value_ranges[i + 1];
            let (min1, max1) = (range1.min(), range1.max());
            let (min2, max2) = (range2.min(), range2.max());
            let d1 = self.derivatives[i];
            let d2 = self.derivatives[i + 1];
            if d1 != 0.0 || d2 != 0.0 {
                let p1 = d1 * x_diff;
                let p2 = d2 * x_diff;
                let min_lerp1 = min1.min(min2);
                let max_lerp1 = max1.max(max2);
                let min_a = p1 - max2 + min1;
                let max_a = p1 - min2 + max1;
                let min_b = -p2 + min2 - max1;
                let max_b = -p2 + max2 - min1;
                let min_lerp2 = min_a.min(min_b);
                let max_lerp2 = max_a.max(max_b);
                min_value = min_value.min(min_lerp1 + 0.25 * min_lerp2);
                max_value = max_value.max(max_lerp1 + 0.25 * max_lerp2);
            }
        }
        Interval::of(min_value, max_value)
    }

    fn linear_extend(
        input: f32,
        locations: &[f32],
        value: f32,
        derivatives: &[f32],
        index: usize,
    ) -> f32 {
        let derivative = derivatives[index];
        if derivative == 0.0 {
            value
        } else {
            value + derivative * (input - locations[index])
        }
    }

    /// `Multipoint.sample(sampler, c)` where the evaluator closure
    /// realises `coordinate.apply(c)` (and recursively for sub-splines).
    pub fn sample(&self, evaluator: &mut dyn FnMut(&I) -> f32) -> f32 {
        Multipoint::sample_parts(
            &self.coordinate,
            &self.derivatives,
            &self.locations,
            &self.values,
            evaluator,
        )
    }

    fn sample_parts(
        coordinate: &I,
        derivatives: &[f32],
        locations: &[f32],
        values: &[CubicSpline<I>],
        evaluator: &mut dyn FnMut(&I) -> f32,
    ) -> f32 {
        let input = evaluator(coordinate);
        if input.is_nan() {
            return f32::NAN;
        }
        let last_index = locations.len() - 1;
        if input <= locations[0] {
            return Multipoint::<I>::linear_extend(
                input,
                locations,
                values.first().expect("non-empty").sample(evaluator),
                derivatives,
                0,
            );
        }
        if input >= locations[last_index] {
            return Multipoint::<I>::linear_extend(
                input,
                locations,
                values[last_index].sample(evaluator),
                derivatives,
                last_index,
            );
        }
        let mut i2 = 1;
        #[allow(clippy::neg_cmp_op_on_partial_ord)] // OG: !(input < locations[i2])
        while i2 < locations.len() - 1 && !(input < locations[i2]) {
            i2 += 1;
        }
        let i1 = i2 - 1;
        let x1 = locations[i1];
        let x2 = locations[i2];
        let y1 = values[i1].sample(evaluator);
        let y2 = values[i2].sample(evaluator);
        let dx = x2 - x1;
        let dy = y2 - y1;
        let t = (input - x1) / dx;
        let a = derivatives[i1] * dx - dy;
        let b = -derivatives[i2] * dx + dy;
        mth::lerp_f32(t, y1, y2) + t * (1.0 - t) * mth::lerp_f32(t, a, b)
    }

    pub fn for_each_coordinate(&self, consumer: &mut dyn FnMut(&I)) {
        consumer(&self.coordinate);
        for spline in &self.values {
            spline.for_each_coordinate(consumer);
        }
    }

    pub fn map_coordinates<R: CoordinateRange>(&self, mapper: &dyn Fn(&I) -> R) -> Multipoint<R> {
        Multipoint::new(
            mapper(&self.coordinate),
            self.locations.clone(),
            self.values
                .iter()
                .map(|v| v.map_coordinates(mapper))
                .collect(),
            self.derivatives.clone(),
        )
    }

    /// private `packToPoints()`
    pub fn pack_to_points(&self) -> Vec<Point<I>>
    where
        I: Clone,
    {
        (0..self.locations.len())
            .map(|p| {
                Point::new(
                    self.locations[p],
                    self.values[p].clone(),
                    self.derivatives[p],
                )
            })
            .collect()
    }

    /// private `createFromPoints(coordinate, points)` (codec path).
    pub fn create_from_points(coordinate: I, points: Vec<Point<I>>) -> Multipoint<I> {
        let mut locations = Vec::with_capacity(points.len());
        let mut values = Vec::with_capacity(points.len());
        let mut derivatives = Vec::with_capacity(points.len());
        for point in points {
            locations.push(point.location);
            values.push(point.value);
            derivatives.push(point.derivative);
        }
        Multipoint::new(coordinate, locations, values, derivatives)
    }
}
