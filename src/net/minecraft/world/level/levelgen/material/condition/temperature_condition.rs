//! Port of `net/minecraft/world/level/levelgen/material/condition/TemperatureCondition`
//! — C3b/G8, TESTED_PARTIAL. Decompiled individually
//! (Vineflower 1.12.0) 2026-12-30; G8 implements compile via
//! Biome.coldEnoughToSnow at the rule context position.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::condition::condition_evaluator::ConditionEvaluator;
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context__lazy_y_condition::LazyYCondition;

pub struct TemperatureCondition;

impl MaterialCondition for TemperatureCondition {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn ConditionEvaluator> {
        Rc::new(Evaluator {
            lazy: LazyYCondition::new(context.clone()),
        })
    }
}

struct Evaluator {
    lazy: LazyYCondition,
}

impl ConditionEvaluator for Evaluator {
    fn test(&self) -> bool {
        let context = self.lazy.context.clone();
        self.lazy.test_with(|| {
            let context_ref = context.borrow();
            match context_ref.get_biome_data() {
                Some(biome) => {
                    biome.cold_enough_to_snow(context_ref.block_pos(), context_ref.get_sea_level())
                }
                None => false,
            }
        })
    }
}
