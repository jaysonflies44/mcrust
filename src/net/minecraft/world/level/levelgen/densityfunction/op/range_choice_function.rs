//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/RangeChoiceFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{
    Axes, DensityFunction,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::range_choice_function__const_sampler::ConstSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::range_choice_function__sampler::Sampler;

pub struct RangeChoiceFunction {
    pub input: Rc<dyn DensityFunction>,
    pub min_inclusive: f32,
    pub max_exclusive: f32,
    pub when_in_range: Rc<dyn DensityFunction>,
    pub when_out_of_range: Rc<dyn DensityFunction>,
}

impl RangeChoiceFunction {
    pub fn new(
        input: Rc<dyn DensityFunction>,
        min_inclusive: f32,
        max_exclusive: f32,
        when_in_range: Rc<dyn DensityFunction>,
        when_out_of_range: Rc<dyn DensityFunction>,
    ) -> RangeChoiceFunction {
        RangeChoiceFunction {
            input,
            min_inclusive,
            max_exclusive,
            when_in_range,
            when_out_of_range,
        }
    }
}

impl DensityFunction for RangeChoiceFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        let input = context.compile(&self.input);
        match (
            self.when_in_range.as_constant(),
            self.when_out_of_range.as_constant(),
        ) {
            (Some(in_value), Some(out_value)) => Rc::new(ConstSampler::new(
                input,
                self.min_inclusive,
                self.max_exclusive,
                in_value,
                out_value,
            )),
            _ => Rc::new(Sampler::new(
                input,
                self.min_inclusive,
                self.max_exclusive,
                context.compile(&self.when_in_range),
                context.compile(&self.when_out_of_range),
            )),
        }
    }

    fn range(&self) -> Interval {
        Interval::encapsulating(&[self.when_in_range.range(), self.when_out_of_range.range()])
    }

    fn domain_axes(&self) -> Axes {
        self.input.domain_axes()
            | self.when_in_range.domain_axes()
            | self.when_out_of_range.domain_axes()
    }

    fn debug_name(&self) -> String {
        "range_choice".to_string()
    }
}
