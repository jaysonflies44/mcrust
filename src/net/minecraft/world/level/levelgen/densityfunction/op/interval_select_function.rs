//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/IntervalSelectFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{
    Axes, DensityFunction,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::interval_select_function__sampler::Sampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::interval_select_function__single_threshold_sampler::SingleThresholdSampler;

pub struct IntervalSelectFunction {
    pub input: Rc<dyn DensityFunction>,
    pub thresholds: Vec<f32>,
    pub functions: Vec<Rc<dyn DensityFunction>>,
}

impl IntervalSelectFunction {
    pub fn new(
        input: Rc<dyn DensityFunction>,
        thresholds: Vec<f32>,
        functions: Vec<Rc<dyn DensityFunction>>,
    ) -> IntervalSelectFunction {
        if thresholds.len() + 1 != functions.len() {
            panic!(
                "Threshold count must be one less than function count: {} thresholds, {} functions",
                thresholds.len(),
                functions.len()
            );
        }
        for i in 1..thresholds.len() {
            if thresholds[i - 1] > thresholds[i] {
                panic!("Thresholds must be ordered from smallest to largest");
            }
        }
        IntervalSelectFunction {
            input,
            thresholds,
            functions,
        }
    }
}

impl DensityFunction for IntervalSelectFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        let input = context.compile(&self.input);
        if self.thresholds.len() == 1 {
            Rc::new(SingleThresholdSampler::new(
                input,
                self.thresholds[0],
                context.compile(&self.functions[0]),
                context.compile(&self.functions[1]),
            ))
        } else {
            Rc::new(Sampler::new(
                input,
                self.thresholds.clone(),
                self.functions.iter().map(|f| context.compile(f)).collect(),
            ))
        }
    }

    fn range(&self) -> Interval {
        Interval::encapsulating(&self.functions.iter().map(|f| f.range()).collect::<Vec<_>>())
    }

    fn domain_axes(&self) -> Axes {
        let mut axes = self.input.domain_axes();
        for function in &self.functions {
            axes |= function.domain_axes();
        }
        axes
    }

    fn debug_name(&self) -> String {
        "interval_select".to_string()
    }
}
