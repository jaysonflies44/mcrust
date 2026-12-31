//! Port of `net/minecraft/world/level/lighting/BlockLightSectionStorage`
//! — C4, TESTED_PARTIAL. Decompiled + bytecode-checked 2026-12-30.
//! Composition wrapper over LayerLightSectionStorage (LightLayer::
//! BLOCK); getLightValue = visible layer or 0 (in the base).

use super::layer_light_section_storage::LayerLightSectionStorage;
use crate::net::minecraft::world::level::light_layer::LightLayer;

#[derive(Clone, Debug)]
pub struct BlockLightSectionStorage {
    pub base: LayerLightSectionStorage,
}

impl Default for BlockLightSectionStorage {
    fn default() -> Self {
        Self::new()
    }
}

impl BlockLightSectionStorage {
    pub fn new() -> Self {
        Self {
            base: LayerLightSectionStorage::new(LightLayer::Block),
        }
    }

    pub fn get_light_value(&self, block_node: i64) -> i32 {
        self.base.get_light_value(block_node)
    }
}
