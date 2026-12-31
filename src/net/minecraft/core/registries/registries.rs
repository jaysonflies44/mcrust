//! Partial port of `net/minecraft/core/registries/Registries` — C1,
//! TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. Only the
//! registry keys C1 needs are ported: ROOT_REGISTRY_NAME
//! (`minecraft:root`, Identifier.withDefaultNamespace("root")), BLOCK
//! (`createRegistryKey("block")`) and ITEM (`createRegistryKey("item")`).
//! The other ~158 registry-key fields and the helper methods remain
//! NOT_STARTED in the ledger for their owning tasks; adding one is a
//! one-line create_registry_key call, exactly as in the original.

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::resources::resource_key::ResourceKey;

pub fn root_registry_name() -> Identifier {
    Identifier::with_default_namespace("root")
}

fn create_registry_key(name: &str) -> ResourceKey {
    ResourceKey::create_registry_key(Identifier::with_default_namespace(name))
}

/// `Registries.BLOCK`
pub fn block() -> ResourceKey {
    create_registry_key("block")
}

/// `Registries.ITEM`
pub fn item() -> ResourceKey {
    create_registry_key("item")
}

/// `Registries.DIMENSION_TYPE` (added C2 for BuiltinDimensionTypes).
pub fn dimension_type() -> ResourceKey {
    create_registry_key("dimension_type")
}
