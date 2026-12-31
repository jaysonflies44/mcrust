//! Port of `net/minecraft/world/level/levelgen/material/condition/YCondition`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::condition::condition_evaluator::ConditionEvaluator;
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context__lazy_y_condition::LazyYCondition;

use crate::net::minecraft::world::level::levelgen::vertical_anchor::VerticalAnchor;

pub struct YCondition {
    pub anchor: VerticalAnchor,
    pub surface_depth_multiplier: i32,
    pub add_stone_depth: bool,
}

impl YCondition {
    pub fn new(
        anchor: VerticalAnchor,
        surface_depth_multiplier: i32,
        add_stone_depth: bool,
    ) -> YCondition {
        YCondition {
            anchor,
            surface_depth_multiplier,
            add_stone_depth,
        }
    }
}

impl MaterialCondition for YCondition {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn ConditionEvaluator> {
        Rc::new(Evaluator {
            lazy: LazyYCondition::new(context.clone()),
            anchor: self.anchor,
            surface_depth_multiplier: self.surface_depth_multiplier,
            add_stone_depth: self.add_stone_depth,
        })
    }
}

struct Evaluator {
    lazy: LazyYCondition,
    anchor: VerticalAnchor,
    surface_depth_multiplier: i32,
    add_stone_depth: bool,
}

impl ConditionEvaluator for Evaluator {
    fn test(&self) -> bool {
        let context_rc = self.lazy.context.clone();
        let anchor = self.anchor;
        let surface_depth_multiplier = self.surface_depth_multiplier;
        let add_stone_depth = self.add_stone_depth;
        self.lazy.test_with(|| {
            let context = context_rc.borrow();
            context.block_y()
                + if add_stone_depth {
                    context.stone_depth_above()
                } else {
                    0
                }
                >= context.resolve_anchor_y(&anchor)
                    + context.surface_depth() * surface_depth_multiplier
        })
    }
}
