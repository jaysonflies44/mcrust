//! Port of `net/minecraft/world/level/block/state/StateHolder`
//! semantics — C1, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. The Java
//! class is the abstract base of BlockState holding owner + parallel
//! property key/value arrays + a neighbors table. Here the value
//! operations are functions over (StateDefinition, values) with the
//! original error messages; BlockState carries the values. Deferred:
//! codec() (serialization), initializeNeighbors table (neighbor lookup
//! is computed by index_of_values, same result).

use super::properties::property::{PropertyValue, Value};
use super::state_definition::StateDefinition;

pub const ID_TAG: &str = "id";
pub const PROPERTIES_TAG: &str = "properties";

pub fn has_property(definition: &StateDefinition, name: &str) -> bool {
    definition.get_property(name).is_some()
}

pub fn get_value(
    definition: &StateDefinition,
    values: &[PropertyValue],
    name: &str,
    owner: &str,
) -> PropertyValue {
    match definition.property_index(name) {
        Some(i) => values[i],
        None => panic!("Cannot get property {name} as it does not exist in {owner}"),
    }
}

pub fn get_optional_value(
    definition: &StateDefinition,
    values: &[PropertyValue],
    name: &str,
) -> Option<PropertyValue> {
    definition.property_index(name).map(|i| values[i])
}

pub fn get_value_or_else(
    definition: &StateDefinition,
    values: &[PropertyValue],
    name: &str,
    default_value: Option<PropertyValue>,
) -> Option<PropertyValue> {
    get_optional_value(definition, values, name).or(default_value)
}

/// `setValue`: returns the new value list; panics with the original
/// messages for unknown property / disallowed value.
pub fn set_value(
    definition: &StateDefinition,
    values: &[PropertyValue],
    name: &str,
    value: PropertyValue,
    owner: &str,
) -> Vec<PropertyValue> {
    let index = match definition.property_index(name) {
        Some(i) => i,
        None => panic!("Cannot set property {name} as it does not exist in {owner}"),
    };
    set_value_internal(definition, values, index, name, value, owner)
}

pub fn try_set_value(
    definition: &StateDefinition,
    values: &[PropertyValue],
    name: &str,
    value: PropertyValue,
    owner: &str,
) -> Vec<PropertyValue> {
    match definition.property_index(name) {
        Some(index) => set_value_internal(definition, values, index, name, value, owner),
        None => values.to_vec(),
    }
}

fn set_value_internal(
    definition: &StateDefinition,
    values: &[PropertyValue],
    property_index: usize,
    name: &str,
    value: PropertyValue,
    owner: &str,
) -> Vec<PropertyValue> {
    let property = &definition.get_properties()[property_index];
    if property.get_internal_index(value) < 0 || !property.get_possible_values().contains(&value) {
        panic!(
            "Cannot set property {name} to {} on {owner}, it is not an allowed value",
            value.serialized_name()
        );
    }
    let mut next = values.to_vec();
    next[property_index] = value;
    next
}

/// `cycle(property)`: next possible value, wrapping to the first.
pub fn cycle(
    definition: &StateDefinition,
    values: &[PropertyValue],
    name: &str,
    owner: &str,
) -> Vec<PropertyValue> {
    let property = definition
        .get_property(name)
        .unwrap_or_else(|| panic!("Cannot get property {name} as it does not exist in {owner}"));
    let current = get_value(definition, values, name, owner);
    let possible = property.get_possible_values();
    let next_index = possible.iter().position(|&v| v == current).unwrap_or(0) + 1;
    let next = if next_index == possible.len() {
        possible[0]
    } else {
        possible[next_index]
    };
    set_value(definition, values, name, next, owner)
}

pub fn get_values(definition: &StateDefinition, values: &[PropertyValue]) -> Vec<Value> {
    definition
        .get_properties()
        .iter()
        .zip(values.iter())
        .map(|(p, &v)| p.value(v))
        .collect()
}

/// StateHolder.toString: `owner` or `owner[name=value,...]`.
pub fn to_string(definition: &StateDefinition, values: &[PropertyValue], owner: &str) -> String {
    if definition.is_singleton_state() {
        owner.to_owned()
    } else {
        let joined = get_values(definition, values)
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(",");
        format!("{owner}[{joined}]")
    }
}
