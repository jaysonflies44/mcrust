//! Port of `net/minecraft/world/level/levelgen/material/condition/SteepCondition`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::condition::condition_evaluator::ConditionEvaluator;
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context__lazy_xz_condition::LazyXZCondition;

pub struct SteepCondition;

impl MaterialCondition for SteepCondition {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn ConditionEvaluator> {
        Rc::new(Evaluator {
            lazy: LazyXZCondition::new(context.clone()),
        })
    }
}

struct Evaluator {
    lazy: LazyXZCondition,
}

impl ConditionEvaluator for Evaluator {
    fn test(&self) -> bool {
        let context = self.lazy.context.clone();
        self.lazy.test_with(|| {
            let context = context.borrow();
            context.surface_gradient_x() <= -4 || context.surface_gradient_z() >= 4
        })
    }
}
