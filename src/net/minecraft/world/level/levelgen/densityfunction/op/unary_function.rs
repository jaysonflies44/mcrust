//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/UnaryFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30. CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{
    Axes, DensityFunction,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__abs_sampler::AbsSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__cube_sampler::CubeSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__leaky_re_lu_sampler::LeakyReLUSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__log_sampler::LogSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__negate_sampler::NegateSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__reciprocal_sampler::ReciprocalSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__sign_sampler::SignSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__sqrt_sampler::SqrtSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__square_sampler::SquareSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__squeeze_sampler::SqueezeSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::unary_function__type_::Type;

pub struct UnaryFunction {
    pub function_type: Type,
    pub input: Rc<dyn DensityFunction>,
}

impl UnaryFunction {
    pub fn new(function_type: Type, input: Rc<dyn DensityFunction>) -> UnaryFunction {
        UnaryFunction {
            function_type,
            input,
        }
    }
}

impl DensityFunction for UnaryFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        let input = context.compile(&self.input);
        match self.function_type {
            Type::Abs => Rc::new(AbsSampler::new(input)),
            Type::Square => Rc::new(SquareSampler::new(input)),
            Type::Cube => Rc::new(CubeSampler::new(input)),
            Type::Sqrt => Rc::new(SqrtSampler::new(input)),
            Type::HalfNegative => Rc::new(LeakyReLUSampler::new(input, 0.5)),
            Type::QuarterNegative => Rc::new(LeakyReLUSampler::new(input, 0.25)),
            Type::Reciprocal => Rc::new(ReciprocalSampler::new(input)),
            Type::Negate => Rc::new(NegateSampler::new(input)),
            Type::Squeeze => Rc::new(SqueezeSampler::new(input)),
            Type::Log => Rc::new(LogSampler::new(input)),
            Type::Sign => Rc::new(SignSampler::new(input)),
        }
    }

    fn range(&self) -> Interval {
        let input_range = self.input.range();
        match self.function_type {
            Type::Abs => Interval::abs(input_range),
            Type::Square => Interval::square(input_range),
            Type::Cube => Interval::pow(input_range, Interval::of_exact(3.0)),
            Type::Sqrt => Interval::pow(input_range, Interval::of_exact(0.5)),
            Type::HalfNegative | Type::QuarterNegative => {
                let negative_factor = if self.function_type == Type::HalfNegative {
                    0.5
                } else {
                    0.25
                };
                Interval::map_monotonic(input_range, |value| {
                    LeakyReLUSampler::apply(negative_factor, value)
                })
            }
            Type::Reciprocal => Interval::reciprocal(input_range),
            Type::Negate => Interval::mul(input_range, Interval::of_exact(-1.0)),
            Type::Squeeze => Interval::map_monotonic(
                Interval::clamp(input_range, -1.0, 1.0),
                SqueezeSampler::apply,
            ),
            Type::Log => Interval::log(input_range),
            Type::Sign => Interval::sign(input_range),
        }
    }

    fn domain_axes(&self) -> Axes {
        self.input.domain_axes()
    }

    fn debug_name(&self) -> String {
        self.function_type.id().to_string()
    }
}
