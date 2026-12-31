//! Port of `net/minecraft/world/level/levelgen/NoiseSpawnFinder$Result`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use crate::net::minecraft::core::block_pos::BlockPos;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Result {
    pub location: BlockPos,
    pub fitness: i64,
}

impl Result {
    pub fn new(location: BlockPos, fitness: i64) -> Result {
        Result { location, fitness }
    }
}
