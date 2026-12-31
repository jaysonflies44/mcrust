//! Port of `net/minecraft/world/item/Item` (+ Item.Properties) — C1,
//! TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. C1 ports
//! the data core: registry identity, description id (item.* or
//! block.* with useBlockDescriptionPrefix), max stack size (default
//! 64 from DataComponents.COMMON_ITEM_COMPONENTS, verified in the
//! decompiled DataComponents), and the property markers the starter
//! items set (cookingFuel, compostable — component values deferred
//! with the data-component system, Phase 6.7). Deferred: all
//! interaction/use methods, component initializer machinery,
//! requiredFeatures, crafting remaining item, model dependant name.

use crate::net::minecraft::resources::resource_key::ResourceKey;

#[derive(Clone, Debug, PartialEq)]
pub struct Properties {
    pub max_stack_size: i32,
    pub use_block_description_prefix: bool,
    /// DataComponents.COOKING_FUEL present (value deferred).
    pub cooking_fuel: bool,
    /// Compostable component present (chance deferred).
    pub compostable: bool,
}

impl Default for Properties {
    fn default() -> Self {
        Self::new()
    }
}

impl Properties {
    pub fn new() -> Self {
        Self {
            // DataComponents.COMMON_ITEM_COMPONENTS: MAX_STACK_SIZE 64.
            max_stack_size: 64,
            use_block_description_prefix: false,
            cooking_fuel: false,
            compostable: false,
        }
    }

    /// `stacksTo(max)` sets MAX_STACK_SIZE component.
    pub fn stacks_to(mut self, max: i32) -> Self {
        self.max_stack_size = max;
        self
    }

    pub fn use_block_description_prefix(mut self) -> Self {
        self.use_block_description_prefix = true;
        self
    }

    pub fn cooking_fuel(mut self) -> Self {
        self.cooking_fuel = true;
        self
    }

    pub fn compostable(mut self) -> Self {
        self.compostable = true;
        self
    }
}

#[derive(Clone, Debug)]
pub struct Item {
    registry_id: i32,
    key: ResourceKey,
    properties: Properties,
    /// Block registry id for BlockItem (BlockItem.block), else None.
    block_id: Option<i32>,
}

impl Item {
    pub fn new(
        registry_id: i32,
        key: ResourceKey,
        properties: Properties,
        block_id: Option<i32>,
    ) -> Self {
        Self {
            registry_id,
            key,
            properties,
            block_id,
        }
    }

    pub fn registry_id(&self) -> i32 {
        self.registry_id
    }

    pub fn key(&self) -> &ResourceKey {
        &self.key
    }

    pub fn properties(&self) -> &Properties {
        &self.properties
    }

    pub fn block_id(&self) -> Option<i32> {
        self.block_id
    }

    pub fn is_block_item(&self) -> bool {
        self.block_id.is_some()
    }

    pub fn get_max_stack_size(&self) -> i32 {
        self.properties.max_stack_size
    }

    /// Util.makeDescriptionId(prefix, id).
    pub fn get_description_id(&self) -> String {
        let prefix = if self.properties.use_block_description_prefix {
            "block"
        } else {
            "item"
        };
        format!(
            "{prefix}.{}.{}",
            self.key.identifier().get_namespace(),
            self.key.identifier().get_path().replace('/', ".")
        )
    }
}
