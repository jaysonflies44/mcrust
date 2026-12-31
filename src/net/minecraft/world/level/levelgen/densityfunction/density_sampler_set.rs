//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/DensitySamplerSet`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler__bound::Bound;

pub trait DensitySamplerSet {
    fn get(&self, function: &Rc<dyn DensityFunction>) -> Bound;

    fn sample_value(
        &self,
        function: &Rc<dyn DensityFunction>,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        self.get(function).sample_value(block_x, block_y, block_z)
    }
}
