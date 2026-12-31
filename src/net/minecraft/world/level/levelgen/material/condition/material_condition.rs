//! Port of
//! `net/minecraft/world/level/levelgen/material/condition/MaterialCondition`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30. Codecs realised as the
//! JSON loader in MaterialRules.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::condition::condition_evaluator::ConditionEvaluator;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;

pub trait MaterialCondition {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn ConditionEvaluator>;
}
