//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/SplineFunction$SplineInput`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;

pub trait SplineInput {
    fn sample_coordinate(
        &mut self,
        coordinate_sampler: &Rc<dyn DensitySampler>,
        coordinate_index: usize,
    ) -> f32;
}
