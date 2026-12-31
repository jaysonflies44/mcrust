//! Partial port of `net/minecraft/core/registries/BuiltInRegistries`
//! — C1, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. OG:
//! `BLOCK = registerDefaultedWithIntrusiveHolders(Registries.BLOCK,
//! "air", staticFieldBootstrap(() -> Blocks.AIR))` and likewise ITEM
//! with default "air". C1 bootstraps exactly those two registries
//! (all OG names in registration order, starter definitions, rest
//! reserved). The other ~98 registries and the bootstrap/freeze
//! machinery (BuiltinRegistryBuilder, freeze order, intrusive
//! holders) remain NOT_STARTED; because reserved entries are unbound,
//! these registries are deliberately not frozen in C1 (freeze would
//! panic, as in OG — see mapped_registry.rs).

use super::registries;
use crate::net::minecraft::core::mapped_registry::MappedRegistry;
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::item::item::Item;
use crate::net::minecraft::world::item::items;
use crate::net::minecraft::world::level::block::block::Block;
use crate::net::minecraft::world::level::block::blocks;

pub struct BuiltInRegistries {
    pub block: MappedRegistry<Block>,
    pub item: MappedRegistry<Item>,
}

impl BuiltInRegistries {
    /// Bootstrap BLOCK + ITEM in OG registration order.
    pub fn bootstrap() -> Self {
        let mut block = MappedRegistry::new(registries::block());
        blocks::register_all(&mut block);
        let mut item = MappedRegistry::new(registries::item());
        items::register_all(&mut item);
        Self { block, item }
    }

    /// DefaultedRegistry default entry: "air" for both BLOCK and ITEM.
    pub fn default_block(&self) -> &Block {
        self.block
            .get_value(&Identifier::with_default_namespace("air"))
            .expect("air block is a starter definition")
    }

    pub fn default_item(&self) -> &Item {
        self.item
            .get_value(&Identifier::with_default_namespace("air"))
            .expect("air item is a starter definition")
    }

    pub fn block_by_name(&self, name: &str) -> Option<&Block> {
        self.block
            .get_value(&Identifier::with_default_namespace(name))
    }

    pub fn item_by_name(&self, name: &str) -> Option<&Item> {
        self.item
            .get_value(&Identifier::with_default_namespace(name))
    }
}
