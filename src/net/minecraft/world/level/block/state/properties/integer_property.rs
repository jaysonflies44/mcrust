//! Port of `.../state/properties/IntegerProperty` — C1, TESTED_PARTIAL.
//! Decompiled individually 2026-12-30, including constructor validation
//! messages. getInternalIndex quirk lives in property.rs.

use super::property::{Property, PropertyKind, PropertyValue};

pub fn create(name: &'static str, min: i32, max: i32) -> Property {
    if min < 0 {
        panic!("Min value of {name} must be 0 or greater");
    }
    if max <= min {
        panic!("Max value of {name} must be greater than min ({min})");
    }
    Property::new(
        name,
        PropertyKind::Integer { min, max },
        (min..=max).map(PropertyValue::Integer).collect(),
    )
}
