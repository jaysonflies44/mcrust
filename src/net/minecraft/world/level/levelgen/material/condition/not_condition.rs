//! Port of `net/minecraft/world/level/levelgen/material/condition/NotCondition`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::condition::condition_evaluator::ConditionEvaluator;
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;

pub struct NotCondition {
    pub target: Rc<dyn MaterialCondition>,
}

impl NotCondition {
    pub fn new(target: Rc<dyn MaterialCondition>) -> NotCondition {
        NotCondition { target }
    }
}

impl MaterialCondition for NotCondition {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn ConditionEvaluator> {
        Rc::new(Evaluator {
            target: self.target.compile(context),
        })
    }
}

struct Evaluator {
    target: Rc<dyn ConditionEvaluator>,
}

impl ConditionEvaluator for Evaluator {
    fn test(&self) -> bool {
        !self.target.test()
    }
}
