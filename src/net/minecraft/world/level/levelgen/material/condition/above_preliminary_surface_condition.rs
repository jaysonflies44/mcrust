//! Port of `net/minecraft/world/level/levelgen/material/condition/AbovePreliminarySurfaceCondition`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::condition::condition_evaluator::ConditionEvaluator;
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;

pub struct AbovePreliminarySurfaceCondition;

impl MaterialCondition for AbovePreliminarySurfaceCondition {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn ConditionEvaluator> {
        Rc::new(Evaluator {
            context: context.clone(),
        })
    }
}

struct Evaluator {
    context: Rc<RefCell<MaterialRuleContext>>,
}

impl ConditionEvaluator for Evaluator {
    fn test(&self) -> bool {
        let mut context = self.context.borrow_mut();
        context.block_y() >= context.get_min_surface_level()
    }
}
