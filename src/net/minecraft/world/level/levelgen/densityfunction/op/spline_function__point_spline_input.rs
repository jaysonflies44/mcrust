//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/SplineFunction$PointSplineInput`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. Per-point coordinate cache (NaN = miss), exactly as OG.

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::spline_function__spline_input::SplineInput;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

pub struct PointSplineInput {
    context: SamplerContext,
    block_x: i32,
    block_y: i32,
    block_z: i32,
    cached_values: Vec<f32>,
}

impl PointSplineInput {
    pub fn new(
        context: SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
        coordinate_count: usize,
    ) -> PointSplineInput {
        PointSplineInput {
            context,
            block_x,
            block_y,
            block_z,
            cached_values: vec![f32::NAN; coordinate_count],
        }
    }
}

impl SplineInput for PointSplineInput {
    fn sample_coordinate(
        &mut self,
        coordinate_sampler: &Rc<dyn DensitySampler>,
        coordinate_index: usize,
    ) -> f32 {
        let cached_value = self.cached_values[coordinate_index];
        if !cached_value.is_nan() {
            return cached_value;
        }
        let value = coordinate_sampler.sample_value(
            &self.context,
            self.block_x,
            self.block_y,
            self.block_z,
        );
        self.cached_values[coordinate_index] = value;
        value
    }
}
