//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/ClampFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{
    Axes, DensityFunction,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::constant_function::ConstantFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::clamp_function__sampler::Sampler;

pub struct ClampFunction {
    pub input: Rc<dyn DensityFunction>,
    pub min: f32,
    pub max: f32,
}

impl ClampFunction {
    pub fn new(input: Rc<dyn DensityFunction>, min: f32, max: f32) -> ClampFunction {
        if max < min {
            panic!("min cannot be greater than max: {min} > {max}");
        }
        ClampFunction { input, min, max }
    }
}

impl DensityFunction for ClampFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        let input_range = self.input.range();
        if input_range.min() >= self.min && input_range.max() <= self.max {
            context.compile(&self.input)
        } else if input_range.max() <= self.min {
            Rc::new(ConstantFunction::new(self.min))
        } else if input_range.min() >= self.max {
            Rc::new(ConstantFunction::new(self.max))
        } else {
            Rc::new(Sampler::new(
                context.compile(&self.input),
                self.min,
                self.max,
            ))
        }
    }

    fn range(&self) -> Interval {
        Interval::clamp(self.input.range(), self.min, self.max)
    }

    fn domain_axes(&self) -> Axes {
        self.input.domain_axes()
    }

    fn debug_name(&self) -> String {
        "clamp".to_string()
    }
}
