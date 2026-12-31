//! Port of `net/minecraft/resources/ResourceKey` — C1, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. The Java
//! class interns instances in a weak-value ConcurrentMap, so identity
//! (`==`) implies equality there; this port compares by value and does
//! not intern (recorded in KNOWN_DIFFERENCES.md). The type parameter is
//! erased: a key is (registry identifier, identifier), exactly the two
//! fields of the original. Deferred: REGISTRY_CODEC /
//! REGISTRY_STREAM_CODEC / codec / streamCodec (serialization codecs),
//! cast (type-level only in Java).

use super::identifier::Identifier;
use crate::net::minecraft::core::registries::registries;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ResourceKey {
    registry_name: Identifier,
    identifier: Identifier,
}

impl ResourceKey {
    /// `ResourceKey.create(registryKey, location)`.
    pub fn create(registry_key: &ResourceKey, location: Identifier) -> Self {
        Self::create_raw(registry_key.identifier.clone(), location)
    }

    /// `ResourceKey.createRegistryKey(root, identifier)`.
    pub fn create_registry_key_with_root(root: Identifier, identifier: Identifier) -> Self {
        Self::create_raw(root, identifier)
    }

    /// `ResourceKey.createRegistryKey(identifier)` — root is
    /// `Registries.ROOT_REGISTRY_NAME` (`minecraft:root`).
    pub fn create_registry_key(identifier: Identifier) -> Self {
        Self::create_registry_key_with_root(registries::root_registry_name(), identifier)
    }

    fn create_raw(registry_name: Identifier, identifier: Identifier) -> Self {
        Self {
            registry_name,
            identifier,
        }
    }

    pub fn is_for(&self, registry: &ResourceKey) -> bool {
        self.registry_name == registry.identifier
    }

    /// `dependent(registryKey, suffix)`.
    pub fn dependent(&self, registry_key: &ResourceKey, suffix: &str) -> Self {
        Self::create(registry_key, self.identifier.with_suffix(suffix))
    }

    /// `dependent(registryKey, decoration)`.
    pub fn dependent_with(
        &self,
        registry_key: &ResourceKey,
        decoration: impl FnOnce(&str) -> String,
    ) -> Self {
        Self::create(registry_key, self.identifier.with_path_modifier(decoration))
    }

    pub fn identifier(&self) -> &Identifier {
        &self.identifier
    }

    pub fn registry(&self) -> &Identifier {
        &self.registry_name
    }

    pub fn registry_key(&self) -> ResourceKey {
        Self::create_registry_key(self.registry_name.clone())
    }
}

impl fmt::Display for ResourceKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ResourceKey[{} / {}]",
            self.registry_name, self.identifier
        )
    }
}
