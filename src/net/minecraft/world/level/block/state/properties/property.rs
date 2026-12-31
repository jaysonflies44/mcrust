//! Port of `net/minecraft/world/level/block/state/properties/Property`
//! (+ nested `Property.Value`) — C1, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. Java's
//! generic `Property<T extends Comparable<T>>` becomes a concrete
//! property with an ordered possible-values list; values are the
//! `PropertyValue` enum (Boolean / Integer / Direction.Axis / generic
//! enum-by-serialized-name). Equality in Java is (value class, name)
//! plus subclass value equality; here kind+name+values. Deferred:
//! codec/valueCodec/parseValue (serialization), generateHashCode's
//! Class.hashCode term (identity-based in Java).

use crate::net::minecraft::core::direction::Axis;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropertyValue {
    Boolean(bool),
    Integer(i32),
    Axis(Axis),
    /// Generic StringRepresentable enum value: serialized name + ordinal.
    Enum {
        serialized_name: &'static str,
        ordinal: usize,
    },
}

impl PropertyValue {
    /// `Property.getName(value)` for the ported property kinds.
    pub fn serialized_name(&self) -> String {
        match self {
            PropertyValue::Boolean(b) => b.to_string(),
            PropertyValue::Integer(i) => i.to_string(),
            PropertyValue::Axis(a) => a.get_serialized_name().to_owned(),
            PropertyValue::Enum {
                serialized_name, ..
            } => (*serialized_name).to_owned(),
        }
    }
}

impl fmt::Display for PropertyValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.serialized_name())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyKind {
    Boolean,
    Integer { min: i32, max: i32 },
    EnumAxis,
    Enum,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Property {
    name: &'static str,
    kind: PropertyKind,
    values: Vec<PropertyValue>,
}

impl Property {
    pub(crate) fn new(name: &'static str, kind: PropertyKind, values: Vec<PropertyValue>) -> Self {
        Self { name, kind, values }
    }

    pub fn get_name(&self) -> &'static str {
        self.name
    }

    pub fn kind(&self) -> PropertyKind {
        self.kind
    }

    pub fn get_possible_values(&self) -> &[PropertyValue] {
        &self.values
    }

    /// `Property.getValue(name)`: parse a serialized value name.
    pub fn get_value(&self, name: &str) -> Option<PropertyValue> {
        self.values
            .iter()
            .copied()
            .find(|v| v.serialized_name() == name)
    }

    /// `Property.getInternalIndex(value)`: index in possible values,
    /// -1 when not an allowed value (IntegerProperty quirk preserved:
    /// values below min yield a negative index, above max yield -1 —
    /// both are < 0 and rejected by StateHolder.setValueInternal).
    pub fn get_internal_index(&self, value: PropertyValue) -> i32 {
        if let (PropertyKind::Integer { min, max }, PropertyValue::Integer(v)) = (self.kind, value)
        {
            return if v <= max { v - min } else { -1 };
        }
        self.values
            .iter()
            .position(|&v| v == value)
            .map(|i| i as i32)
            .unwrap_or(-1)
    }

    /// `Property.value(value)` — the nested Value record.
    pub fn value(&self, value: PropertyValue) -> Value {
        Value {
            property_name: self.name,
            value,
        }
    }
}

impl fmt::Display for Property {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Property{{name={}, values={:?}}}",
            self.name,
            self.values
                .iter()
                .map(|v| v.serialized_name())
                .collect::<Vec<_>>()
        )
    }
}

/// `Property.Value<T>` record: (property, value), toString
/// `name=value` as used by StateHolder.toString.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Value {
    pub property_name: &'static str,
    pub value: PropertyValue,
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}={}", self.property_name, self.value.serialized_name())
    }
}
