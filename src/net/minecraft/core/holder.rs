//! Port of `net/minecraft/core/Holder` (sealed interface + Direct +
//! Reference + Kind) — C1, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. Adaptations:
//! a Reference holder here is (key, numeric id) into its owning
//! MappedRegistry instead of a live object reference with bindable
//! value/tags/components; value resolution goes through the registry.
//! Deferred: tags()/is(TagKey) (tag system), components()/
//! areComponentsBound/bindComponents (data components), canSerializeIn
//! (HolderOwner), unwrap Either (represented by the enum itself).
//! Direct holders carry their value, as in the original record.

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::resources::resource_key::ResourceKey;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Reference,
    Direct,
}

/// `Holder.Reference<T>` reduced to its registry identity: the key it is
/// bound to and its numeric id in the owning registry. `id` is
/// `IdMap::DEFAULT` (-1) for a stand-alone holder not yet registered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    key: ResourceKey,
    id: i32,
}

impl Reference {
    pub fn create_stand_alone(key: ResourceKey) -> Self {
        Self {
            key,
            id: super::id_map::DEFAULT,
        }
    }

    pub fn new(key: ResourceKey, id: i32) -> Self {
        Self { key, id }
    }

    pub fn key(&self) -> &ResourceKey {
        &self.key
    }

    pub fn id(&self) -> i32 {
        self.id
    }

    pub fn is_bound(&self) -> bool {
        self.id != super::id_map::DEFAULT
    }

    pub fn is_identifier(&self, key: &Identifier) -> bool {
        self.key.identifier() == key
    }

    pub fn is_key(&self, key: &ResourceKey) -> bool {
        &self.key == key
    }

    pub fn kind(&self) -> Kind {
        Kind::Reference
    }

    pub fn get_registered_name(&self) -> String {
        self.key.identifier().to_string()
    }
}

impl fmt::Display for Reference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Reference{{{}=#{}}}", self.key, self.id)
    }
}

/// `Holder<T>`: either a registry Reference or a Direct value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Holder<T> {
    Reference(Reference),
    Direct(T),
}

impl<T> Holder<T> {
    pub fn direct(value: T) -> Self {
        Holder::Direct(value)
    }

    pub fn kind(&self) -> Kind {
        match self {
            Holder::Reference(_) => Kind::Reference,
            Holder::Direct(_) => Kind::Direct,
        }
    }

    pub fn is_bound(&self) -> bool {
        match self {
            Holder::Reference(r) => r.is_bound(),
            Holder::Direct(_) => true,
        }
    }

    pub fn unwrap_key(&self) -> Option<&ResourceKey> {
        match self {
            Holder::Reference(r) => Some(r.key()),
            Holder::Direct(_) => None,
        }
    }

    pub fn get_registered_name_if_present(&self) -> Option<String> {
        self.unwrap_key().map(|k| k.identifier().to_string())
    }

    pub fn get_registered_name(&self) -> String {
        self.get_registered_name_if_present()
            .unwrap_or_else(|| "[unregistered]".to_owned())
    }

    pub fn is_identifier(&self, key: &Identifier) -> bool {
        match self {
            Holder::Reference(r) => r.is_identifier(key),
            Holder::Direct(_) => false,
        }
    }

    pub fn is_key(&self, key: &ResourceKey) -> bool {
        match self {
            Holder::Reference(r) => r.is_key(key),
            Holder::Direct(_) => false,
        }
    }
}
