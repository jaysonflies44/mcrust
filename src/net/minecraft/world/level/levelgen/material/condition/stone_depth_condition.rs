//! Port of `net/minecraft/world/level/levelgen/material/condition/StoneDepthCondition`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::condition::condition_evaluator::ConditionEvaluator;
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context__lazy_y_condition::LazyYCondition;

use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::levelgen::placement::cave_surface::CaveSurface;

pub struct StoneDepthCondition {
    pub offset: i32,
    pub add_surface_depth: bool,
    pub secondary_depth_range: i32,
    pub surface_type: CaveSurface,
}

impl StoneDepthCondition {
    pub fn new(
        offset: i32,
        add_surface_depth: bool,
        secondary_depth_range: i32,
        surface_type: CaveSurface,
    ) -> StoneDepthCondition {
        StoneDepthCondition {
            offset,
            add_surface_depth,
            secondary_depth_range,
            surface_type,
        }
    }
}

impl MaterialCondition for StoneDepthCondition {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn ConditionEvaluator> {
        Rc::new(Evaluator {
            lazy: LazyYCondition::new(context.clone()),
            ceiling: self.surface_type == CaveSurface::Ceiling,
            offset: self.offset,
            add_surface_depth: self.add_surface_depth,
            secondary_depth_range: self.secondary_depth_range,
        })
    }
}

struct Evaluator {
    lazy: LazyYCondition,
    ceiling: bool,
    offset: i32,
    add_surface_depth: bool,
    secondary_depth_range: i32,
}

impl ConditionEvaluator for Evaluator {
    fn test(&self) -> bool {
        let context_rc = self.lazy.context.clone();
        let ceiling = self.ceiling;
        let offset = self.offset;
        let add_surface_depth = self.add_surface_depth;
        let secondary_depth_range = self.secondary_depth_range;
        self.lazy.test_with(|| {
            let mut context = context_rc.borrow_mut();
            let stone_depth = if ceiling {
                context.stone_depth_below()
            } else {
                context.stone_depth_above()
            };
            let surface_depth = if add_surface_depth {
                context.surface_depth()
            } else {
                0
            };
            let secondary_surface_depth = if secondary_depth_range == 0 {
                0
            } else {
                mth::map_f64(
                    context.get_surface_secondary(),
                    -1.0,
                    1.0,
                    0.0,
                    secondary_depth_range as f64,
                ) as i32
            };
            stone_depth <= 1 + offset + surface_depth + secondary_surface_depth
        })
    }
}
