//! Port of `net/minecraft/world/phys/HitResult$Type` — C7,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c7.py). Enum order MISS, BLOCK,
//! ENTITY is OG ordinal order.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitResultType {
    Miss,
    Block,
    Entity,
}

impl HitResultType {
    pub const VALUES: [HitResultType; 3] = [
        HitResultType::Miss,
        HitResultType::Block,
        HitResultType::Entity,
    ];
    pub fn ordinal(self) -> usize {
        match self {
            HitResultType::Miss => 0,
            HitResultType::Block => 1,
            HitResultType::Entity => 2,
        }
    }
}
