//! Partial port of `.../state/properties/BlockStateProperties` — C1,
//! TESTED_PARTIAL. Decompiled individually 2026-12-30; only the
//! properties the starter set uses are ported, with exact OG
//! definitions: PERSISTENT/SNOWY/WATERLOGGED BooleanProperty,
//! AXIS EnumProperty<Direction.Axis> (all), DISTANCE
//! IntegerProperty("distance", 1, 7) with MAX_DISTANCE = 7.
//! All other fields remain NOT_STARTED in the ledger.

use super::property::Property;
use super::{boolean_property, enum_property, integer_property};

pub const MAX_DISTANCE: i32 = 7;

pub fn persistent() -> Property {
    boolean_property::create("persistent")
}

pub fn snowy() -> Property {
    boolean_property::create("snowy")
}

pub fn waterlogged() -> Property {
    boolean_property::create("waterlogged")
}

pub fn axis() -> Property {
    enum_property::create_all_axis("axis")
}

pub fn distance() -> Property {
    integer_property::create("distance", 1, 7)
}

/// LEVEL = IntegerProperty("level", 0, 15) (LiquidBlock, G9).
pub fn level() -> Property {
    integer_property::create("level", 0, 15)
}

/// HORIZONTAL_FACING = EnumProperty.create("facing",
/// Direction.class, Direction.Plane.HORIZONTAL) — values in
/// Plane.HORIZONTAL order NORTH, EAST, SOUTH, WEST
/// (LeafLitterBlock, stream J).
pub fn horizontal_facing() -> Property {
    enum_property::create_enum(
        "facing",
        &[("north", 2), ("east", 5), ("south", 3), ("west", 4)],
    )
}

/// SEGMENT_AMOUNT = IntegerProperty("segment_amount", 1, 4)
/// (LeafLitterBlock, stream J).
pub fn segment_amount() -> Property {
    integer_property::create("segment_amount", 1, 4)
}

/// STAGE = IntegerProperty("stage", 0, 1) (SaplingBlock,
/// stream J).
pub fn stage() -> Property {
    integer_property::create("stage", 0, 1)
}
