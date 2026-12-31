//! Port of `net/minecraft/world/level/levelgen/material/condition/VerticalGradientCondition`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::condition::condition_evaluator::ConditionEvaluator;
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context__lazy_y_condition::LazyYCondition;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;
use crate::net::minecraft::world::level::levelgen::vertical_anchor::VerticalAnchor;

pub struct VerticalGradientCondition {
    pub random_name: Identifier,
    pub true_at_and_below: VerticalAnchor,
    pub false_at_and_above: VerticalAnchor,
}

impl VerticalGradientCondition {
    pub fn new(
        random_name: Identifier,
        true_at_and_below: VerticalAnchor,
        false_at_and_above: VerticalAnchor,
    ) -> VerticalGradientCondition {
        VerticalGradientCondition {
            random_name,
            true_at_and_below,
            false_at_and_above,
        }
    }
}

impl MaterialCondition for VerticalGradientCondition {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn ConditionEvaluator> {
        let (true_at_and_below, false_at_and_above, random_factory) = {
            let context_ref = context.borrow();
            (
                context_ref.resolve_anchor_y(&self.true_at_and_below),
                context_ref.resolve_anchor_y(&self.false_at_and_above),
                context_ref.get_or_create_random_factory(&self.random_name),
            )
        };
        Rc::new(Evaluator {
            lazy: LazyYCondition::new(context.clone()),
            true_at_and_below,
            false_at_and_above,
            random_factory,
        })
    }
}

struct Evaluator {
    lazy: LazyYCondition,
    true_at_and_below: i32,
    false_at_and_above: i32,
    random_factory: Rc<dyn PositionalRandomFactory>,
}

impl ConditionEvaluator for Evaluator {
    fn test(&self) -> bool {
        let context_rc = self.lazy.context.clone();
        let true_at_and_below = self.true_at_and_below;
        let false_at_and_above = self.false_at_and_above;
        let random_factory = self.random_factory.clone();
        self.lazy.test_with(|| {
            let (block_x, block_y, block_z) = {
                let context = context_rc.borrow();
                (context.block_x(), context.block_y(), context.block_z())
            };
            if block_y <= true_at_and_below {
                return true;
            }
            if block_y >= false_at_and_above {
                return false;
            }
            let probability = mth::map_f64(
                block_y as f64,
                true_at_and_below as f64,
                false_at_and_above as f64,
                1.0,
                0.0,
            );
            let mut random = random_factory.at_xyz(block_x, block_y, block_z);
            (random.next_float() as f64) < probability
        })
    }
}
