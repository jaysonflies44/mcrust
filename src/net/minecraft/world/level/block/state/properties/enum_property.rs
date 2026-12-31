//! Port of `.../state/properties/EnumProperty` — C1, TESTED_PARTIAL.
//! Decompiled individually 2026-12-30: empty value list panics with
//! "Trying to make empty EnumProperty '<name>'"; possible values keep
//! the order given (enum declaration order for create(name, class)).

use super::property::{Property, PropertyKind, PropertyValue};
use crate::net::minecraft::core::direction::Axis;

pub fn create_axis(name: &'static str, values: &[Axis]) -> Property {
    if values.is_empty() {
        panic!("Trying to make empty EnumProperty '{name}'");
    }
    Property::new(
        name,
        PropertyKind::EnumAxis,
        values.iter().map(|&a| PropertyValue::Axis(a)).collect(),
    )
}

/// `EnumProperty.create(name, Direction.Axis.class)` — all constants.
pub fn create_all_axis(name: &'static str) -> Property {
    create_axis(name, &Axis::VALUES)
}

pub fn create_enum(name: &'static str, values: &[(&'static str, usize)]) -> Property {
    if values.is_empty() {
        panic!("Trying to make empty EnumProperty '{name}'");
    }
    Property::new(
        name,
        PropertyKind::Enum,
        values
            .iter()
            .map(|&(serialized_name, ordinal)| PropertyValue::Enum {
                serialized_name,
                ordinal,
            })
            .collect(),
    )
}
