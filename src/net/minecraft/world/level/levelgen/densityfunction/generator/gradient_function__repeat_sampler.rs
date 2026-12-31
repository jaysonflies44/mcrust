//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/GradientFunction$RepeatSampler`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. `sampleVolume` deferred. Note: Java
//! `Math.floorMod/floorDiv` with a negative coordinate_range (from >
//! to) is realised by `rem_euclid/div_euclid`, which match for
//! negative divisors too.

use crate::net::minecraft::core::direction::Axis;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::gradient_function__gradient_sampler::GradientSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RepeatSampler {
    pub axis: Axis,
    pub from_coordinate: i32,
    pub coordinate_range: i32,
    pub from_value: f32,
    pub coordinate_factor: f32,
}

impl RepeatSampler {
    pub fn new(
        axis: Axis,
        from_coordinate: i32,
        coordinate_range: i32,
        from_value: f32,
        coordinate_factor: f32,
    ) -> RepeatSampler {
        RepeatSampler {
            axis,
            from_coordinate,
            coordinate_range,
            from_value,
            coordinate_factor,
        }
    }
}

impl GradientSampler for RepeatSampler {
    fn axis(&self) -> Axis {
        self.axis
    }

    fn compute(&self, coordinate: i32) -> f32 {
        let relative_coordinate = coordinate - self.from_coordinate;
        self.from_value
            + relative_coordinate.rem_euclid(self.coordinate_range) as f32 * self.coordinate_factor
    }
}

impl DensitySampler for RepeatSampler {
    fn sample_value(
        &self,
        _context: &SamplerContext,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        self.compute(self.axis.choose(block_x, block_y, block_z))
    }
}
