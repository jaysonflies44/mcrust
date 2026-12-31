//! Port of `net/minecraft/world/level/levelgen/VerticalAnchor` —
//! C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30. Codec deferred (single-key dispatch
//! on Type with an int offset in [DimensionType.MIN_Y, MAX_Y]).

use crate::net::minecraft::world::level::levelgen::vertical_anchor__context::Context;
use crate::net::minecraft::world::level::levelgen::vertical_anchor__type_::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerticalAnchor {
    pub anchor_type: Type,
    pub offset: i32,
}

impl VerticalAnchor {
    pub fn new(anchor_type: Type, offset: i32) -> VerticalAnchor {
        VerticalAnchor {
            anchor_type,
            offset,
        }
    }

    pub fn absolute(value: i32) -> VerticalAnchor {
        VerticalAnchor::new(Type::Absolute, value)
    }

    pub fn above_bottom(offset: i32) -> VerticalAnchor {
        VerticalAnchor::new(Type::AboveBottom, offset)
    }

    pub fn below_top(offset: i32) -> VerticalAnchor {
        VerticalAnchor::new(Type::BelowTop, offset)
    }

    pub fn bottom() -> VerticalAnchor {
        VerticalAnchor::above_bottom(0)
    }

    pub fn top() -> VerticalAnchor {
        VerticalAnchor::below_top(0)
    }

    pub fn relative_to_sea_level(offset: i32) -> VerticalAnchor {
        VerticalAnchor::new(Type::RelativeToSeaLevel, offset)
    }

    pub fn sea_level() -> VerticalAnchor {
        VerticalAnchor::relative_to_sea_level(0)
    }

    pub fn resolve_y(&self, context: Context) -> i32 {
        match self.anchor_type {
            Type::Absolute => self.offset,
            Type::AboveBottom => context.min_y + self.offset,
            Type::BelowTop => context.max_y() - self.offset,
            Type::RelativeToSeaLevel => context.sea_level + self.offset,
        }
    }
}

impl std::fmt::Display for VerticalAnchor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {}",
            self.offset,
            self.anchor_type.get_serialized_name()
        )
    }
}
