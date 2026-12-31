//! Port of `net/minecraft/world/level/block/SandBlock` — C7,
//! TESTED_PARTIAL (evidence_c7.py). SandBlock ->
//! ColoredFallingBlock -> FallingBlock; dust colour traced C1
//! (14406560). Behaviour is FallingBlock's; kind marker is
//! BlockKind::FallingSand in block.rs.

pub const DUST_COLOR: i32 = 14406560;
