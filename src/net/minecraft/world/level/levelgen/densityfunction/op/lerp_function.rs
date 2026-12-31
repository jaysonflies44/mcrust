//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/LerpFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{
    Axes, DensityFunction,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::lerp_function__const_first_sampler::ConstFirstSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::lerp_function__const_second_sampler::ConstSecondSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::lerp_function__sampler::Sampler;

pub struct LerpFunction {
    pub alpha: Rc<dyn DensityFunction>,
    pub first: Rc<dyn DensityFunction>,
    pub second: Rc<dyn DensityFunction>,
}

impl LerpFunction {
    pub fn new(
        alpha: Rc<dyn DensityFunction>,
        first: Rc<dyn DensityFunction>,
        second: Rc<dyn DensityFunction>,
    ) -> LerpFunction {
        LerpFunction {
            alpha,
            first,
            second,
        }
    }
}

impl DensityFunction for LerpFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        let alpha = context.compile(&self.alpha);
        if let Some(first_value) = self.first.as_constant() {
            Rc::new(ConstFirstSampler::new(
                alpha,
                first_value,
                context.compile(&self.second),
            ))
        } else if let Some(second_value) = self.second.as_constant() {
            Rc::new(ConstSecondSampler::new(
                alpha,
                context.compile(&self.first),
                second_value,
            ))
        } else {
            Rc::new(Sampler::new(
                alpha,
                context.compile(&self.first),
                context.compile(&self.second),
            ))
        }
    }

    fn range(&self) -> Interval {
        Interval::lerp(self.alpha.range(), self.first.range(), self.second.range())
    }

    fn domain_axes(&self) -> Axes {
        self.alpha.domain_axes() | self.first.domain_axes() | self.second.domain_axes()
    }

    fn debug_name(&self) -> String {
        "lerp".to_string()
    }
}
