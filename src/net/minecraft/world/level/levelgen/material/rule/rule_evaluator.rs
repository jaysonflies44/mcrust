//! Port of
//! `net/minecraft/world/level/levelgen/material/rule/RuleEvaluator`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30. Returns null (None) when
//! the rule does not apply.

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::rule::block_rule::MaterialBlockState;

pub trait RuleEvaluator {
    fn try_apply(&self, block_x: i32, block_y: i32, block_z: i32)
        -> Option<Rc<MaterialBlockState>>;
}
