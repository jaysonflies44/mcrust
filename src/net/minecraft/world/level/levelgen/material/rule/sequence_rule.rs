//! Port of `net/minecraft/world/level/levelgen/material/rule/SequenceRule`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::rule::block_rule::MaterialBlockState;
use crate::net::minecraft::world::level::levelgen::material::rule::material_rule::MaterialRule;
use crate::net::minecraft::world::level::levelgen::material::rule::rule_evaluator::RuleEvaluator;

pub struct SequenceRule {
    pub sequence: Vec<Rc<dyn MaterialRule>>,
}

impl SequenceRule {
    pub fn new(sequence: Vec<Rc<dyn MaterialRule>>) -> SequenceRule {
        SequenceRule { sequence }
    }
}

impl MaterialRule for SequenceRule {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn RuleEvaluator> {
        if self.sequence.len() == 1 {
            return self.sequence[0].compile(context);
        }
        Rc::new(Evaluator {
            sequence: self
                .sequence
                .iter()
                .map(|rule| rule.compile(context))
                .collect(),
        })
    }
}

struct Evaluator {
    sequence: Vec<Rc<dyn RuleEvaluator>>,
}

impl RuleEvaluator for Evaluator {
    fn try_apply(
        &self,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> Option<Rc<MaterialBlockState>> {
        for rule in &self.sequence {
            let state = rule.try_apply(block_x, block_y, block_z);
            if state.is_some() {
                return state;
            }
        }
        None
    }
}
