//! Port of `net/minecraft/world/level/lighting/SkyLightSectionStorage`
//! — C4, TESTED_PARTIAL. Decompiled + bytecode-checked 2026-12-30.
//! Composition wrapper over LayerLightSectionStorage (LightLayer::
//! SKY); sky overrides (getLightValue upward scan returning 15
//! above data, createDataLayer repeatFirstLayer / DataLayer(15)
//! when light on, onNodeAdded/Removed topSections tracking,
//! hasLightDataAtOrBelow/isAboveData/getTopSectionY/
//! getBottomSectionY) live in the base matched on layer.

use super::layer_light_section_storage::LayerLightSectionStorage;
use crate::net::minecraft::world::level::light_layer::LightLayer;

#[derive(Clone, Debug)]
pub struct SkyLightSectionStorage {
    pub base: LayerLightSectionStorage,
}

impl Default for SkyLightSectionStorage {
    fn default() -> Self {
        Self::new()
    }
}

impl SkyLightSectionStorage {
    pub fn new() -> Self {
        Self {
            base: LayerLightSectionStorage::new(LightLayer::Sky),
        }
    }

    pub fn get_light_value(&self, block_node: i64) -> i32 {
        self.base.get_light_value(block_node)
    }

    pub fn get_light_value_updating(&self, block_node: i64, updating: bool) -> i32 {
        self.base.get_sky_light_value(block_node, updating)
    }

    pub fn has_light_data_at_or_below(&self, section_y: i32) -> bool {
        self.base.has_light_data_at_or_below(section_y)
    }

    pub fn is_above_data(&self, section_node: i64) -> bool {
        self.base.is_above_data(section_node)
    }

    pub fn get_top_section_y(&self, zero_node: i64) -> i32 {
        self.base.get_top_section_y(zero_node)
    }

    pub fn get_bottom_section_y(&self) -> i32 {
        self.base.get_bottom_section_y()
    }
}
