//! Port of `SkyLightSectionStorage$SkyDataLayerStorageMap` — C4,
//! TESTED_PARTIAL. Fields currentLowestY + topSections
//! (defaultReturnValue = currentLowestY) live in
//! LayerLightSectionStorage under the composition adaptation;
//! copy() clones map + topSections + currentLowestY (base Clone).

use super::data_layer_storage_map::DataLayerStorageMap;

pub type SkyDataLayerStorageMap = DataLayerStorageMap;
