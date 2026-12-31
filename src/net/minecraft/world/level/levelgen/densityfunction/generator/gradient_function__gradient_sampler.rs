//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/GradientFunction$GradientSampler`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. The static volume sampler is deferred with
//! sampleVolume.

use crate::net::minecraft::core::direction::Axis;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;

pub trait GradientSampler: DensitySampler {
    fn axis(&self) -> Axis;
    fn compute(&self, coordinate: i32) -> f32;
}
