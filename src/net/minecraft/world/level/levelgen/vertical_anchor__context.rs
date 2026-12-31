//! Port of `net/minecraft/world/level/levelgen/VerticalAnchor$Context`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. The `from(LevelAccessor)` / `from(ChunkGenerator,
//! LevelHeightAccessor)` factories are deferred with those types;
//! RandomState.createForTesting builds the context directly from
//! NoiseSettings + sea level.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Context {
    pub min_y: i32,
    pub height: i32,
    pub sea_level: i32,
}

impl Context {
    pub fn new(min_y: i32, height: i32, sea_level: i32) -> Context {
        Context {
            min_y,
            height,
            sea_level,
        }
    }

    pub fn max_y(&self) -> i32 {
        self.min_y + self.height - 1
    }
}
