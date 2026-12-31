//! Port of `.../state/properties/BooleanProperty` — C1, TESTED_PARTIAL.
//! Decompiled individually 2026-12-30: VALUES = [true, false]
//! (TRUE_INDEX 0, FALSE_INDEX 1) — order matters for state indexing.

use super::property::{Property, PropertyKind, PropertyValue};

pub fn create(name: &'static str) -> Property {
    Property::new(
        name,
        PropertyKind::Boolean,
        vec![PropertyValue::Boolean(true), PropertyValue::Boolean(false)],
    )
}
