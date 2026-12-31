//! Port of `net/minecraft/world/level/levelgen/material/rule/ConditionRule`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::rule::block_rule::MaterialBlockState;
use crate::net::minecraft::world::level::levelgen::material::rule::material_rule::MaterialRule;
use crate::net::minecraft::world::level::levelgen::material::rule::rule_evaluator::RuleEvaluator;

use crate::net::minecraft::world::level::levelgen::material::condition::condition_evaluator::ConditionEvaluator;
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;

pub struct ConditionRule {
    pub if_true: Rc<dyn MaterialCondition>,
    pub then_run: Rc<dyn MaterialRule>,
}

impl ConditionRule {
    pub fn new(
        if_true: Rc<dyn MaterialCondition>,
        then_run: Rc<dyn MaterialRule>,
    ) -> ConditionRule {
        ConditionRule { if_true, then_run }
    }
}

impl MaterialRule for ConditionRule {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn RuleEvaluator> {
        Rc::new(Evaluator {
            if_true: self.if_true.compile(context),
            then_run: self.then_run.compile(context),
        })
    }
}

struct Evaluator {
    if_true: Rc<dyn ConditionEvaluator>,
    then_run: Rc<dyn RuleEvaluator>,
}

impl RuleEvaluator for Evaluator {
    fn try_apply(
        &self,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> Option<Rc<MaterialBlockState>> {
        if !self.if_true.test() {
            None
        } else {
            self.then_run.try_apply(block_x, block_y, block_z)
        }
    }
}
