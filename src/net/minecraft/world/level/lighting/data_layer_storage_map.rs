//! Port of `net/minecraft/world/level/lighting/DataLayerStorageMap`
//! — C4, TESTED_PARTIAL. Decompiled + bytecode-checked 2026-12-30.
//!
//! Section-node -> DataLayer map with a 2-entry lookup cache
//! (CACHE_SIZE=2, keys initialised to Long.MAX_VALUE). Adaptation:
//! the cache stores section keys only and re-reads the map (Java
//! caches the DataLayer reference; observable values identical
//! because setLayer/copyDataLayer clear or bypass consistently —
//! copyDataLayer and clearCache are ported, setLayer does not
//! clear in OG either). copy() is per-subclass in OG
//! (Block/SkyDataLayerStorageMap); here `copy_map` clones the map
//! with a cleared, enabled cache, matching the subclass ctors.

use std::collections::HashMap;

use crate::net::minecraft::world::level::chunk::data_layer::DataLayer;

const CACHE_SIZE: usize = 2;

#[derive(Clone, Debug)]
pub struct DataLayerStorageMap {
    last_section_keys: [i64; CACHE_SIZE],
    cache_enabled: bool,
    pub(crate) map: HashMap<i64, DataLayer>,
}

impl Default for DataLayerStorageMap {
    fn default() -> Self {
        Self::new()
    }
}

impl DataLayerStorageMap {
    pub fn new() -> Self {
        let mut map = Self {
            last_section_keys: [0; CACHE_SIZE],
            cache_enabled: true,
            map: HashMap::new(),
        };
        map.clear_cache();
        map
    }

    pub fn from_map(map: HashMap<i64, DataLayer>) -> Self {
        let mut this = Self {
            last_section_keys: [0; CACHE_SIZE],
            cache_enabled: true,
            map,
        };
        this.clear_cache();
        this
    }

    /// Subclass copy(): new map object over a cloned map.
    pub fn copy_map(&self) -> DataLayerStorageMap {
        DataLayerStorageMap::from_map(self.map.clone())
    }

    pub fn copy_data_layer(&mut self, section_node: i64) -> &mut DataLayer {
        let new_layer = self
            .map
            .get(&section_node)
            .expect("copyDataLayer on missing section (OG NPE)")
            .copy();
        self.map.insert(section_node, new_layer);
        self.clear_cache();
        self.map.get_mut(&section_node).expect("just inserted")
    }

    pub fn has_layer(&self, section_node: i64) -> bool {
        self.map.contains_key(&section_node)
    }

    pub fn get_layer(&mut self, section_node: i64) -> Option<&DataLayer> {
        if self.cache_enabled {
            for key in self.last_section_keys {
                if section_node == key {
                    return self.map.get(&section_node);
                }
            }
        }
        if !self.map.contains_key(&section_node) {
            return None;
        }
        if self.cache_enabled {
            for i in (1..CACHE_SIZE).rev() {
                self.last_section_keys[i] = self.last_section_keys[i - 1];
            }
            self.last_section_keys[0] = section_node;
        }
        self.map.get(&section_node)
    }

    /// Cache-free read (adaptation for &self callers; same value).
    pub fn get_layer_ref(&self, section_node: i64) -> Option<&DataLayer> {
        self.map.get(&section_node)
    }

    pub fn get_layer_mut(&mut self, section_node: i64) -> Option<&mut DataLayer> {
        self.map.get_mut(&section_node)
    }

    pub fn remove_layer(&mut self, section_node: i64) -> Option<DataLayer> {
        self.map.remove(&section_node)
    }

    pub fn set_layer(&mut self, section_node: i64, layer: DataLayer) {
        self.map.insert(section_node, layer);
    }

    pub fn clear_cache(&mut self) {
        self.last_section_keys = [i64::MAX; CACHE_SIZE];
    }

    pub fn disable_cache(&mut self) {
        self.cache_enabled = false;
    }
}
