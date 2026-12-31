//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/SplineFunction$SamplerCoordinate`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

use std::rc::Rc;

use crate::net::minecraft::util::cubic_spline__multipoint::CoordinateRange;
use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::spline_function__spline_input::SplineInput;

#[derive(Clone)]
pub struct SamplerCoordinate {
    pub sampler: Rc<dyn DensitySampler>,
    pub index: usize,
    pub range: Interval,
}

impl SamplerCoordinate {
    pub fn new(
        sampler: Rc<dyn DensitySampler>,
        index: usize,
        range: Interval,
    ) -> SamplerCoordinate {
        SamplerCoordinate {
            sampler,
            index,
            range,
        }
    }

    pub fn apply(&self, input: &mut dyn SplineInput) -> f32 {
        input.sample_coordinate(&self.sampler, self.index)
    }
}

impl CoordinateRange for SamplerCoordinate {
    fn coordinate_range(&self) -> Interval {
        self.range
    }
}
