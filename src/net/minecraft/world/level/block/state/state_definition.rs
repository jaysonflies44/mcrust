//! Port of `net/minecraft/world/level/block/state/StateDefinition`
//! — C1, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. Traced
//! semantics: properties are stored sorted by name
//! (ImmutableSortedMap), states are the cartesian product of possible
//! values in that sorted property order (Guava Lists.cartesianProduct:
//! last property varies fastest), a property-less definition has one
//! singleton state, any() is the first state. Deferred: propertiesCodec
//! (serialization), Builder/Factory nested types as separate classes
//! (construction is direct here), NAME_PATTERN validation is applied
//! in `new`.

use super::properties::property::{Property, PropertyValue};

#[derive(Clone, Debug, PartialEq)]
pub struct StateDefinition {
    properties: Vec<Property>, // sorted by name, as ImmutableSortedMap
    states: Vec<Vec<PropertyValue>>,
}

impl StateDefinition {
    pub fn new(mut properties: Vec<Property>) -> Self {
        for p in &properties {
            assert!(
                is_valid_property_name(p.get_name()),
                "invalid property name {}",
                p.get_name()
            );
        }
        properties.sort_by(|a, b| a.get_name().cmp(b.get_name()));
        // Cartesian product, last property varies fastest.
        let mut states: Vec<Vec<PropertyValue>> = vec![Vec::new()];
        for property in &properties {
            let mut next = Vec::with_capacity(states.len() * property.get_possible_values().len());
            for prefix in &states {
                for &value in property.get_possible_values() {
                    let mut state = prefix.clone();
                    state.push(value);
                    next.push(state);
                }
            }
            states = next;
        }
        Self { properties, states }
    }

    pub fn get_properties(&self) -> &[Property] {
        &self.properties
    }

    pub fn get_property(&self, name: &str) -> Option<&Property> {
        self.properties.iter().find(|p| p.get_name() == name)
    }

    pub fn property_index(&self, name: &str) -> Option<usize> {
        self.properties.iter().position(|p| p.get_name() == name)
    }

    /// All possible states as value lists, in OG order.
    pub fn get_possible_states(&self) -> &[Vec<PropertyValue>] {
        &self.states
    }

    pub fn state_count(&self) -> usize {
        self.states.len()
    }

    /// `any()`: first state.
    pub fn any_values(&self) -> &[PropertyValue] {
        &self.states[0]
    }

    pub fn is_singleton_state(&self) -> bool {
        self.properties.is_empty()
    }

    pub fn index_of_values(&self, values: &[PropertyValue]) -> Option<usize> {
        self.states.iter().position(|s| s.as_slice() == values)
    }
}

/// StateDefinition.NAME_PATTERN = ^[a-z0-9_]+$
fn is_valid_property_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}
