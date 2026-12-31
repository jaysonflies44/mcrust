//! Port of `net/minecraft/world/level/dimension/BuiltinDimensionTypes`
//! — C2, TESTED_PARTIAL. Decompiled individually 2026-12-30:
//! OVERWORLD=register("overworld"), NETHER=register("the_nether"),
//! END=register("the_end"), OVERWORLD_CAVES=register("overworld_caves"),
//! where register(id) = ResourceKey.create(Registries.DIMENSION_TYPE,
//! Identifier.withDefaultNamespace(id)).

use crate::net::minecraft::core::registries::registries;
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::resources::resource_key::ResourceKey;

fn register(id: &str) -> ResourceKey {
    ResourceKey::create(
        &registries::dimension_type(),
        Identifier::with_default_namespace(id),
    )
}

pub fn overworld() -> ResourceKey {
    register("overworld")
}

pub fn nether() -> ResourceKey {
    register("the_nether")
}

pub fn end() -> ResourceKey {
    register("the_end")
}

pub fn overworld_caves() -> ResourceKey {
    register("overworld_caves")
}
