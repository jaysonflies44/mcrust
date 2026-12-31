//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/BlendDensityFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{
    Axes, DensityFunction,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::blend_density_function__sampler::Sampler;

pub struct BlendDensityFunction {
    pub input: Rc<dyn DensityFunction>,
}

impl BlendDensityFunction {
    pub fn new(input: Rc<dyn DensityFunction>) -> BlendDensityFunction {
        BlendDensityFunction { input }
    }
}

impl DensityFunction for BlendDensityFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        Rc::new(Sampler::new(context.compile(&self.input)))
    }

    fn range(&self) -> Interval {
        Interval::INFINITE
    }

    fn domain_axes(&self) -> Axes {
        self.input.domain_axes()
    }

    fn debug_name(&self) -> String {
        "blend_density".to_string()
    }
}
