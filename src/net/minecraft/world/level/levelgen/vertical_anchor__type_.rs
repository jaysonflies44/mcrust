//! Port of `net/minecraft/world/level/levelgen/VerticalAnchor$Type` —
//! C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    Absolute,
    AboveBottom,
    BelowTop,
    RelativeToSeaLevel,
}

impl Type {
    pub fn values() -> [Type; 4] {
        [
            Type::Absolute,
            Type::AboveBottom,
            Type::BelowTop,
            Type::RelativeToSeaLevel,
        ]
    }

    pub fn get_serialized_name(&self) -> &'static str {
        match self {
            Type::Absolute => "absolute",
            Type::AboveBottom => "above_bottom",
            Type::BelowTop => "below_top",
            Type::RelativeToSeaLevel => "relative_to_sea_level",
        }
    }

    pub fn by_serialized_name(name: &str) -> Option<Type> {
        Type::values()
            .into_iter()
            .find(|t| t.get_serialized_name() == name)
    }
}
