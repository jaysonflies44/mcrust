//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/ConstantFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. CODEC / rewriteChildren deferred. Note: this struct is
//! also its own sampler (ConstantFunction$Sampler is a separate
//! record with the same value; compile returns that sampler type).

use std::rc::Rc;

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{Axes, DensityFunction, NO_AXES};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::constant_function__sampler::Sampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConstantFunction {
    pub value: f32,
}

impl ConstantFunction {
    pub fn new(value: f32) -> ConstantFunction {
        ConstantFunction { value }
    }
}

impl DensityFunction for ConstantFunction {
    fn compile_sampler(&self, _context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        Rc::new(Sampler::new(self.value))
    }

    fn range(&self) -> Interval {
        Interval::of_exact(self.value)
    }

    fn domain_axes(&self) -> Axes {
        NO_AXES
    }

    fn debug_name(&self) -> String {
        format!("constant({})", self.value)
    }

    fn as_constant(&self) -> Option<f32> {
        Some(self.value)
    }
}

impl DensitySampler for ConstantFunction {
    fn sample_value(&self, _context: &SamplerContext, _x: i32, _y: i32, _z: i32) -> f32 {
        self.value
    }
}
