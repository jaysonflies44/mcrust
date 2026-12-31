//! Port of `net/minecraft/world/level/levelgen/material/rule/BandlandsRule`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::rule::block_rule::MaterialBlockState;
use crate::net::minecraft::world::level::levelgen::material::rule::material_rule::MaterialRule;
use crate::net::minecraft::world::level::levelgen::material::rule::rule_evaluator::RuleEvaluator;

pub struct BandlandsRule;

impl MaterialRule for BandlandsRule {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn RuleEvaluator> {
        Rc::new(Evaluator {
            context: context.clone(),
        })
    }
}

struct Evaluator {
    context: Rc<RefCell<MaterialRuleContext>>,
}

impl RuleEvaluator for Evaluator {
    fn try_apply(
        &self,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> Option<Rc<MaterialBlockState>> {
        Some(self.context.borrow().get_band(block_x, block_y, block_z))
    }
}
