//! Port of
//! `net/minecraft/world/level/levelgen/material/rule/MaterialRule`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30. Codecs realised as the
//! JSON loader in MaterialRules (string = registry reference,
//! object dispatches on `type`).

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::rule::rule_evaluator::RuleEvaluator;

pub trait MaterialRule {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn RuleEvaluator>;
}
