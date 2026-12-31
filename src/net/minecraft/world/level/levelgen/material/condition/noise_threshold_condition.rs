//! Port of `net/minecraft/world/level/levelgen/material/condition/NoiseThresholdCondition`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::condition::condition_evaluator::ConditionEvaluator;
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context___1::NoiseSampler2d;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context___2::NoiseSampler3d;

pub struct NoiseThresholdCondition {
    pub noise: Identifier,
    pub min_threshold: f64,
    pub max_threshold: f64,
    pub is_3d: bool,
}

impl NoiseThresholdCondition {
    pub fn new(
        noise: Identifier,
        min_threshold: f64,
        max_threshold: f64,
        is_3d: bool,
    ) -> NoiseThresholdCondition {
        NoiseThresholdCondition {
            noise,
            min_threshold,
            max_threshold,
            is_3d,
        }
    }
}

enum Sampler {
    TwoD(Rc<NoiseSampler2d>),
    ThreeD(Rc<NoiseSampler3d>),
}

impl MaterialCondition for NoiseThresholdCondition {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn ConditionEvaluator> {
        let sampler = {
            let mut context_ref = context.borrow_mut();
            if self.is_3d {
                Sampler::ThreeD(context_ref.get_noise_sampler_3d(&self.noise))
            } else {
                Sampler::TwoD(context_ref.get_noise_sampler_2d(&self.noise))
            }
        };
        Rc::new(Evaluator {
            context: context.clone(),
            sampler,
            min_threshold: self.min_threshold,
            max_threshold: self.max_threshold,
        })
    }
}

struct Evaluator {
    context: Rc<RefCell<MaterialRuleContext>>,
    sampler: Sampler,
    min_threshold: f64,
    max_threshold: f64,
}

impl ConditionEvaluator for Evaluator {
    fn test(&self) -> bool {
        let context = self.context.borrow();
        let value = match &self.sampler {
            Sampler::TwoD(sampler) => sampler.get_as_double(&context),
            Sampler::ThreeD(sampler) => sampler.get_as_double(&context),
        };
        value >= self.min_threshold && value <= self.max_threshold
    }
}
