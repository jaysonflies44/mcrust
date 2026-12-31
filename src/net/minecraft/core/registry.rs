//! Port of `net/minecraft/core/Registry` — C1, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. The Java
//! interface extends IdMap/Keyable/RegistryLookup with ~51 methods;
//! C1 ports the static register helpers that Blocks/Items actually use
//! (`Registry.register(registry, key, value)` returns the value) on top
//! of MappedRegistry, plus the key() identity. Deferred: codec /
//! byNameCodec / holderByNameCodec, tags, datapack/registry-access
//! surface, freeze/lifecycle defaults beyond MappedRegistry::freeze.

use super::holder::Reference;
use super::mapped_registry::MappedRegistry;
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::resources::resource_key::ResourceKey;

/// `Registry.register(WritableRegistry, ResourceKey, value)` — in Java
/// this returns the registered value; here it returns the holder
/// reference (the value lives in the registry).
pub fn register<T>(registry: &mut MappedRegistry<T>, key: ResourceKey, value: T) -> Reference {
    registry.register(key, value)
}

/// `Registry.register(registry, Identifier, value)`: the key is created
/// in the registry's own registry key.
pub fn register_by_identifier<T>(
    registry: &mut MappedRegistry<T>,
    location: Identifier,
    value: T,
) -> Reference {
    let key = ResourceKey::create(registry.key(), location);
    registry.register(key, value)
}

/// `Registry.register(registry, String, value)`: default namespace.
pub fn register_by_name<T>(registry: &mut MappedRegistry<T>, name: &str, value: T) -> Reference {
    register_by_identifier(registry, Identifier::with_default_namespace(name), value)
}

/// `Registry.registerForHolder(registry, key, value)`.
pub fn register_for_holder<T>(
    registry: &mut MappedRegistry<T>,
    key: ResourceKey,
    value: T,
) -> Reference {
    registry.register(key, value)
}
