//! Port of
//! `net/minecraft/world/level/levelgen/material/condition/ConditionEvaluator`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

pub trait ConditionEvaluator {
    fn test(&self) -> bool;
}
