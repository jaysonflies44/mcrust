//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/PowFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{
    Axes, DensityFunction,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::pow_function__const_base_sampler::ConstBaseSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::pow_function__const_exponent_sampler::ConstExponentSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::pow_function__sampler::Sampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__cube_sampler::CubeSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__reciprocal_sampler::ReciprocalSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__sqrt_sampler::SqrtSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__square_sampler::SquareSampler;

pub struct PowFunction {
    pub base: Rc<dyn DensityFunction>,
    pub exponent: Rc<dyn DensityFunction>,
}

impl PowFunction {
    pub fn new(base: Rc<dyn DensityFunction>, exponent: Rc<dyn DensityFunction>) -> PowFunction {
        PowFunction { base, exponent }
    }

    fn compile_const_exponent(
        base: Rc<dyn DensitySampler>,
        exponent: f32,
    ) -> Rc<dyn DensitySampler> {
        let abs_exponent = exponent.abs();
        let special_sampler: Rc<dyn DensitySampler> = if abs_exponent == 0.5 {
            Rc::new(SqrtSampler::new(base))
        } else if abs_exponent == 1.0 {
            base
        } else if abs_exponent == 2.0 {
            Rc::new(SquareSampler::new(base))
        } else if abs_exponent == 3.0 {
            Rc::new(CubeSampler::new(base))
        } else {
            return Rc::new(ConstExponentSampler::new(base, exponent));
        };
        if exponent >= 0.0 {
            special_sampler
        } else {
            Rc::new(ReciprocalSampler::new(special_sampler))
        }
    }
}

impl DensityFunction for PowFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        let base = context.compile(&self.base);
        let exponent = context.compile(&self.exponent);
        if let Some(base_value) = self.base.as_constant() {
            Rc::new(ConstBaseSampler::new(base_value, exponent))
        } else if let Some(exponent_value) = self.exponent.as_constant() {
            PowFunction::compile_const_exponent(base, exponent_value)
        } else {
            Rc::new(Sampler::new(base, exponent))
        }
    }

    fn range(&self) -> Interval {
        Interval::pow(self.base.range(), self.exponent.range())
    }

    fn domain_axes(&self) -> Axes {
        self.base.domain_axes() | self.exponent.domain_axes()
    }

    fn debug_name(&self) -> String {
        "pow".to_string()
    }
}
