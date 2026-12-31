//! Port of `BlockLightSectionStorage$BlockDataLayerStorageMap` —
//! C4, TESTED_PARTIAL. copy() = new map over cloned map; the map
//! type itself is DataLayerStorageMap (composition adaptation).

use super::data_layer_storage_map::DataLayerStorageMap;

pub type BlockDataLayerStorageMap = DataLayerStorageMap;
