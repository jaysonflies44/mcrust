//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/TilingMode` —
//! C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TilingMode {
    ClampToEdge,
    Repeat,
    MirroredRepeat,
}

impl TilingMode {
    pub fn values() -> [TilingMode; 3] {
        [
            TilingMode::ClampToEdge,
            TilingMode::Repeat,
            TilingMode::MirroredRepeat,
        ]
    }

    pub fn get_serialized_name(&self) -> &'static str {
        match self {
            TilingMode::ClampToEdge => "clamp_to_edge",
            TilingMode::Repeat => "repeat",
            TilingMode::MirroredRepeat => "mirrored_repeat",
        }
    }

    pub fn by_serialized_name(name: &str) -> Option<TilingMode> {
        TilingMode::values()
            .into_iter()
            .find(|mode| mode.get_serialized_name() == name)
    }
}
