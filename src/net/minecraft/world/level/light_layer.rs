//! Port of `net/minecraft/world/level/LightLayer` — C4,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30: plain enum SKY, BLOCK (ordinal order as declared).

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LightLayer {
    Sky,
    Block,
}

impl LightLayer {
    pub const VALUES: [LightLayer; 2] = [LightLayer::Sky, LightLayer::Block];

    pub fn ordinal(self) -> usize {
        match self {
            LightLayer::Sky => 0,
            LightLayer::Block => 1,
        }
    }
}
