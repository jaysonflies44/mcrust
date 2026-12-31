//! Port of
//! `net/minecraft/world/level/levelgen/material/MaterialRules$DensityGetter`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30. OG `get()` reads the
//! enclosing context position; here the context is passed in.

use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;

pub trait DensityGetter {
    fn get(&self, context: &MaterialRuleContext) -> f32;
}
