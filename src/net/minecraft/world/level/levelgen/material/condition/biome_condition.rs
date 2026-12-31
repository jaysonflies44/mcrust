//! Port of `net/minecraft/world/level/levelgen/material/condition/BiomeCondition`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::condition::condition_evaluator::ConditionEvaluator;
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context__lazy_y_condition::LazyYCondition;

use crate::net::minecraft::resources::identifier::Identifier;

pub struct BiomeCondition {
    pub biomes: Vec<Identifier>,
}

impl BiomeCondition {
    pub fn new(biomes: Vec<Identifier>) -> BiomeCondition {
        BiomeCondition { biomes }
    }
}

impl MaterialCondition for BiomeCondition {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn ConditionEvaluator> {
        {
            let context_ref = context.borrow();
            if let Some(possible_biomes) = context_ref.possible_biomes() {
                if self
                    .biomes
                    .iter()
                    .all(|biome| !possible_biomes.contains(biome))
                {
                    return Rc::new(ConstEvaluator(false));
                }
                if possible_biomes
                    .iter()
                    .all(|possible| self.biomes.contains(possible))
                {
                    return Rc::new(ConstEvaluator(true));
                }
            }
        }
        Rc::new(Evaluator {
            lazy: LazyYCondition::new(context.clone()),
            biomes: self.biomes.clone(),
        })
    }
}

struct ConstEvaluator(bool);

impl ConditionEvaluator for ConstEvaluator {
    fn test(&self) -> bool {
        self.0
    }
}

struct Evaluator {
    lazy: LazyYCondition,
    biomes: Vec<Identifier>,
}

impl ConditionEvaluator for Evaluator {
    fn test(&self) -> bool {
        let context = self.lazy.context.clone();
        let biomes = &self.biomes;
        self.lazy
            .test_with(|| biomes.contains(&context.borrow().get_biome()))
    }
}
