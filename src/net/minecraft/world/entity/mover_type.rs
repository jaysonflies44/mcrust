//! Partial port of `net/minecraft/world/entity/MoverType` — C6,
//! TESTED_PARTIAL. Decompiled individually 2026-12-30.
//! Enum constants + isServerAndClientSimulated subset.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoverType {
    Self_,
    Player,
    Piston,
    ShulkerBox,
    Shulker,
}

impl MoverType {
    /// OG: `return this != SELF;`
    pub fn is_server_and_client_simulated(self) -> bool {
        self != MoverType::Self_
    }
}
