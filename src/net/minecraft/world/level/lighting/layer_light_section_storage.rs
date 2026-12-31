//! Port of `net/minecraft/world/level/lighting/LayerLightSectionStorage`
//! — C4, TESTED_PARTIAL.
//!
//! Decompiled individually + bytecode-checked 2026-12-30. Section
//! lifecycle: updateSectionStatus tracks hasData + 26-neighbor
//! counts; a section gets a DataLayer while its state byte is
//! nonzero (has data or any filled neighbor), removal is deferred
//! to markNewInconsistencies. Two maps: updating (engine writes)
//! and visible (readers), swapped by swapSectionMap after
//! runLightUpdates, which also fires onLightUpdate for affected
//! sections. queuedSections carries externally supplied layers
//! (client light packets / retained data).
//!
//! Adaptations (composition, documented): OG subclasses
//! Block/SkyLightSectionStorage override getLightValue,
//! createDataLayer, onNodeAdded/onNodeRemoved; here one struct
//! carries `layer` plus the sky-only fields (currentLowestY,
//! topSections from SkyDataLayerStorageMap) and matches on layer
//! at exactly those override points. The wrappers in
//! block_light_section_storage.rs / sky_light_section_storage.rs
//! keep the class-per-file traceability. chunkSource is passed to
//! swapSectionMap instead of stored (borrow rules); the
//! synchronized queuedSections map is a plain HashMap (single
//! thread in the base slice).

use std::collections::{HashMap, HashSet};

use super::data_layer_storage_map::DataLayerStorageMap;
use super::layer_light_section_storage__section_state as section_state;
use super::layer_light_section_storage__section_type::SectionType;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::world::level::chunk::data_layer::DataLayer;
use crate::net::minecraft::world::level::chunk::light_chunk_getter::LightChunkGetter;
use crate::net::minecraft::world::level::light_layer::LightLayer;

#[derive(Clone, Debug)]
pub struct LayerLightSectionStorage {
    layer: LightLayer,
    section_states: HashMap<i64, i8>,
    columns_with_sources: HashSet<i64>,
    visible_section_data: DataLayerStorageMap,
    updating_section_data: DataLayerStorageMap,
    changed_sections: HashSet<i64>,
    sections_affected_by_light_updates: HashSet<i64>,
    queued_sections: HashMap<i64, DataLayer>,
    columns_to_retain_queued_data_for: HashSet<i64>,
    to_remove: HashSet<i64>,
    has_inconsistencies: bool,
    // SkyLightSectionStorage.SkyDataLayerStorageMap fields.
    current_lowest_y: i32,
    top_sections: HashMap<i64, i32>,
}

impl LayerLightSectionStorage {
    pub fn new(layer: LightLayer) -> Self {
        let updating = DataLayerStorageMap::new();
        let mut visible = updating.copy_map();
        visible.disable_cache();
        Self {
            layer,
            section_states: HashMap::new(),
            columns_with_sources: HashSet::new(),
            visible_section_data: visible,
            updating_section_data: updating,
            changed_sections: HashSet::new(),
            sections_affected_by_light_updates: HashSet::new(),
            queued_sections: HashMap::new(),
            columns_to_retain_queued_data_for: HashSet::new(),
            to_remove: HashSet::new(),
            has_inconsistencies: false,
            current_lowest_y: i32::MAX,
            top_sections: HashMap::new(),
        }
    }

    pub fn layer(&self) -> LightLayer {
        self.layer
    }

    pub fn storing_light_for_section(&mut self, section_node: i64) -> bool {
        self.get_data_layer(section_node, true).is_some()
    }

    pub fn storing_light_for_section_ref(&self, section_node: i64) -> bool {
        self.updating_section_data.has_layer(section_node)
    }

    pub fn get_data_layer(&mut self, section_node: i64, updating: bool) -> Option<&DataLayer> {
        if updating {
            self.updating_section_data.get_layer(section_node)
        } else {
            self.visible_section_data.get_layer(section_node)
        }
    }

    pub fn get_data_layer_to_write(&mut self, section_node: i64) -> Option<&mut DataLayer> {
        if !self.updating_section_data.has_layer(section_node) {
            return None;
        }
        if self.changed_sections.insert(section_node) {
            let copy = self
                .updating_section_data
                .get_layer_ref(section_node)
                .expect("checked above")
                .copy();
            self.updating_section_data.set_layer(section_node, copy);
            self.updating_section_data.clear_cache();
        }
        self.updating_section_data.get_layer_mut(section_node)
    }

    pub fn get_data_layer_data(&self, section_node: i64) -> Option<DataLayer> {
        // OG returns the live layer; clone is the Rust equivalent
        // for packet/save consumers (C9).
        if let Some(layer) = self.queued_sections.get(&section_node) {
            return Some(layer.clone());
        }
        self.visible_section_data
            .get_layer_ref(section_node)
            .cloned()
    }

    /// Block: visible layer or 0. Sky: SkyLightSectionStorage
    /// getLightValue (see sky_light_section_storage.rs docs).
    pub fn get_light_value(&self, block_node: i64) -> i32 {
        match self.layer {
            LightLayer::Block => {
                let section_node = SectionPos::block_to_section(block_node);
                match self.visible_section_data.get_layer_ref(section_node) {
                    None => 0,
                    Some(layer) => layer.get(
                        SectionPos::section_relative(BlockPos::get_x_long(block_node)),
                        SectionPos::section_relative(BlockPos::get_y_long(block_node)),
                        SectionPos::section_relative(BlockPos::get_z_long(block_node)),
                    ),
                }
            }
            LightLayer::Sky => self.get_sky_light_value(block_node, false),
        }
    }

    pub fn get_sky_light_value(&self, mut block_node: i64, updating: bool) -> i32 {
        let mut section_node = SectionPos::block_to_section(block_node);
        let mut section_y = SectionPos::y_long(section_node);
        let sections = if updating {
            &self.updating_section_data
        } else {
            &self.visible_section_data
        };
        let top_section = self.top_section_of(SectionPos::get_zero_node(section_node));
        if top_section != self.current_lowest_y && section_y < top_section {
            let mut layer = sections.get_layer_ref(section_node);
            if layer.is_none() {
                block_node = BlockPos::get_flat_index(block_node);
                while layer.is_none() {
                    section_y += 1;
                    if section_y >= top_section {
                        return 15;
                    }
                    section_node = SectionPos::offset_long(section_node, Direction::Up);
                    layer = sections.get_layer_ref(section_node);
                }
            }
            let layer = layer.expect("found above");
            layer.get(
                SectionPos::section_relative(BlockPos::get_x_long(block_node)),
                SectionPos::section_relative(BlockPos::get_y_long(block_node)),
                SectionPos::section_relative(BlockPos::get_z_long(block_node)),
            )
        } else if updating && !self.light_on_in_section(section_node) {
            0
        } else {
            15
        }
    }

    fn top_section_of(&self, zero_node: i64) -> i32 {
        // Long2IntOpenHashMap defaultReturnValue = currentLowestY.
        self.top_sections
            .get(&zero_node)
            .copied()
            .unwrap_or(self.current_lowest_y)
    }

    pub fn get_stored_level(&mut self, block_node: i64) -> i32 {
        let section_node = SectionPos::block_to_section(block_node);
        let layer = self
            .get_data_layer(section_node, true)
            .expect("getStoredLevel on section without layer (OG NPE)");
        layer.get(
            SectionPos::section_relative(BlockPos::get_x_long(block_node)),
            SectionPos::section_relative(BlockPos::get_y_long(block_node)),
            SectionPos::section_relative(BlockPos::get_z_long(block_node)),
        )
    }

    pub fn set_stored_level(&mut self, block_node: i64, level: i32) {
        let section_node = SectionPos::block_to_section(block_node);
        if self.changed_sections.insert(section_node) {
            self.updating_section_data.copy_data_layer(section_node);
        }
        let layer = self
            .updating_section_data
            .get_layer_mut(section_node)
            .expect("setStoredLevel on section without layer (OG NPE)");
        layer.set(
            SectionPos::section_relative(BlockPos::get_x_long(block_node)),
            SectionPos::section_relative(BlockPos::get_y_long(block_node)),
            SectionPos::section_relative(BlockPos::get_z_long(block_node)),
            level,
        );
        let mut affected = Vec::new();
        SectionPos::around_and_at_block_pos(
            BlockPos::get_x_long(block_node),
            BlockPos::get_y_long(block_node),
            BlockPos::get_z_long(block_node),
            &mut |node| affected.push(node),
        );
        self.sections_affected_by_light_updates.extend(affected);
    }

    pub fn mark_section_and_neighbors_as_affected(&mut self, section_node: i64) {
        let x = SectionPos::x_long(section_node);
        let y = SectionPos::y_long(section_node);
        let z = SectionPos::z_long(section_node);
        for offset_z in -1..=1 {
            for offset_x in -1..=1 {
                for offset_y in -1..=1 {
                    self.sections_affected_by_light_updates
                        .insert(SectionPos::as_long_xyz(
                            x + offset_x,
                            y + offset_y,
                            z + offset_z,
                        ));
                }
            }
        }
    }

    fn create_data_layer(&mut self, section_node: i64) -> DataLayer {
        if let Some(queued) = self.queued_sections.get(&section_node) {
            return queued.clone();
        }
        if self.layer == LightLayer::Sky {
            // SkyLightSectionStorage.createDataLayer.
            let top_section = self.top_section_of(SectionPos::get_zero_node(section_node));
            if top_section != self.current_lowest_y
                && SectionPos::y_long(section_node) < top_section
            {
                let mut above_section = SectionPos::offset_long(section_node, Direction::Up);
                loop {
                    if let Some(above) = self.get_data_layer(above_section, true) {
                        return repeat_first_layer(above);
                    }
                    above_section = SectionPos::offset_long(above_section, Direction::Up);
                }
            }
            return if self.light_on_in_section(section_node) {
                DataLayer::with_default_value(15)
            } else {
                DataLayer::new()
            };
        }
        DataLayer::new()
    }

    pub fn has_inconsistencies(&self) -> bool {
        self.has_inconsistencies
    }

    pub fn mark_new_inconsistencies(&mut self) {
        if !self.has_inconsistencies {
            return;
        }
        self.has_inconsistencies = false;
        let to_remove: Vec<i64> = self.to_remove.iter().copied().collect();
        for node in &to_remove {
            let queued = self.queued_sections.remove(node);
            let stored = self.updating_section_data.remove_layer(*node);
            if self
                .columns_to_retain_queued_data_for
                .contains(&SectionPos::get_zero_node(*node))
            {
                if let Some(queued) = queued {
                    self.queued_sections.insert(*node, queued);
                } else if let Some(stored) = stored {
                    self.queued_sections.insert(*node, stored);
                }
            }
        }
        self.updating_section_data.clear_cache();
        for node in &to_remove {
            self.on_node_removed(*node);
            self.changed_sections.insert(*node);
        }
        self.to_remove.clear();
        let queued: Vec<(i64, DataLayer)> = self
            .queued_sections
            .iter()
            .map(|(k, v)| (*k, v.clone()))
            .collect();
        for (section_node, data) in queued {
            if self.storing_light_for_section_ref(section_node) {
                let same = self
                    .updating_section_data
                    .get_layer_ref(section_node)
                    .map(|l| l == &data)
                    .unwrap_or(false);
                if !same {
                    self.updating_section_data.set_layer(section_node, data);
                    self.changed_sections.insert(section_node);
                }
                self.queued_sections.remove(&section_node);
            }
        }
        self.updating_section_data.clear_cache();
    }

    fn on_node_added(&mut self, section_node: i64) {
        if self.layer != LightLayer::Sky {
            return;
        }
        let y = SectionPos::y_long(section_node);
        if self.current_lowest_y > y {
            self.current_lowest_y = y;
        }
        let zero_node = SectionPos::get_zero_node(section_node);
        let old_top = self.top_section_of(zero_node);
        if old_top < y + 1 {
            self.top_sections.insert(zero_node, y + 1);
        }
    }

    fn on_node_removed(&mut self, section_node: i64) {
        if self.layer != LightLayer::Sky {
            return;
        }
        let zero_node = SectionPos::get_zero_node(section_node);
        let mut y = SectionPos::y_long(section_node);
        if self.top_section_of(zero_node) == y + 1 {
            let mut new_top_section = section_node;
            while !self.storing_light_for_section_ref(new_top_section)
                && self.has_light_data_at_or_below(y)
            {
                new_top_section = SectionPos::offset_long(new_top_section, Direction::Down);
                y -= 1;
            }
            if self.storing_light_for_section_ref(new_top_section) {
                self.top_sections.insert(zero_node, y + 1);
            } else {
                self.top_sections.remove(&zero_node);
            }
        }
    }

    pub fn set_light_enabled(&mut self, zero_node: i64, enable: bool) {
        if enable {
            self.columns_with_sources.insert(zero_node);
        } else {
            self.columns_with_sources.remove(&zero_node);
        }
    }

    pub fn light_on_in_section(&self, section_node: i64) -> bool {
        self.columns_with_sources
            .contains(&SectionPos::get_zero_node(section_node))
    }

    pub fn light_on_in_column(&self, section_zero_node: i64) -> bool {
        self.columns_with_sources.contains(&section_zero_node)
    }

    pub fn retain_data(&mut self, zero_node: i64, retain: bool) {
        if retain {
            self.columns_to_retain_queued_data_for.insert(zero_node);
        } else {
            self.columns_to_retain_queued_data_for.remove(&zero_node);
        }
    }

    pub fn queue_section_data(&mut self, section_node: i64, data: Option<DataLayer>) {
        match data {
            Some(data) => {
                self.queued_sections.insert(section_node, data);
                self.has_inconsistencies = true;
            }
            None => {
                self.queued_sections.remove(&section_node);
            }
        }
    }

    pub fn update_section_status(&mut self, section_node: i64, section_empty: bool) {
        let state = self.section_states.get(&section_node).copied().unwrap_or(0);
        let new_state = section_state::has_data_set(state, !section_empty);
        if state != new_state {
            self.put_section_state(section_node, new_state);
            let neighbor_increment = if section_empty { -1 } else { 1 };
            for offset_x in -1..=1 {
                for offset_y in -1..=1 {
                    for offset_z in -1..=1 {
                        if offset_x != 0 || offset_y != 0 || offset_z != 0 {
                            let neighbor_node = SectionPos::offset_long_xyz(
                                section_node,
                                offset_x,
                                offset_y,
                                offset_z,
                            );
                            let neighbor_state = self
                                .section_states
                                .get(&neighbor_node)
                                .copied()
                                .unwrap_or(0);
                            let updated = section_state::neighbor_count_set(
                                neighbor_state,
                                section_state::neighbor_count(neighbor_state) + neighbor_increment,
                            );
                            self.put_section_state(neighbor_node, updated);
                        }
                    }
                }
            }
        }
    }

    fn put_section_state(&mut self, section_node: i64, state: i8) {
        if state != 0 {
            let previous = self.section_states.insert(section_node, state).unwrap_or(0);
            if previous == 0 {
                self.initialize_section(section_node);
            }
        } else if self.section_states.remove(&section_node).unwrap_or(0) != 0 {
            self.remove_section(section_node);
        }
    }

    fn initialize_section(&mut self, section_node: i64) {
        if !self.to_remove.remove(&section_node) {
            let layer = self.create_data_layer(section_node);
            self.updating_section_data.set_layer(section_node, layer);
            self.changed_sections.insert(section_node);
            self.on_node_added(section_node);
            self.mark_section_and_neighbors_as_affected(section_node);
            self.has_inconsistencies = true;
        }
    }

    fn remove_section(&mut self, section_node: i64) {
        self.to_remove.insert(section_node);
        self.has_inconsistencies = true;
    }

    pub fn swap_section_map(&mut self, chunk_source: &dyn LightChunkGetter) {
        if !self.changed_sections.is_empty() {
            let mut copy = self.updating_section_data.copy_map();
            copy.disable_cache();
            self.visible_section_data = copy;
            self.changed_sections.clear();
        }
        if !self.sections_affected_by_light_updates.is_empty() {
            let affected: Vec<i64> = self.sections_affected_by_light_updates.drain().collect();
            for section_node in affected {
                chunk_source.on_light_update(self.layer, SectionPos::of_long(section_node));
            }
        }
    }

    pub fn get_debug_section_type(&self, section_node: i64) -> SectionType {
        section_state::section_type(self.section_states.get(&section_node).copied().unwrap_or(0))
    }

    // SkyLightSectionStorage helpers.
    pub fn has_light_data_at_or_below(&self, section_y: i32) -> bool {
        section_y >= self.current_lowest_y
    }

    pub fn is_above_data(&self, section_node: i64) -> bool {
        let top_section = self.top_section_of(SectionPos::get_zero_node(section_node));
        top_section == self.current_lowest_y || SectionPos::y_long(section_node) >= top_section
    }

    pub fn get_top_section_y(&self, zero_node: i64) -> i32 {
        self.top_section_of(zero_node)
    }

    pub fn get_bottom_section_y(&self) -> i32 {
        self.current_lowest_y
    }
}

/// SkyLightSectionStorage.repeatFirstLayer: repeat the bottom
/// 128-byte layer through all 16 layers.
fn repeat_first_layer(data: &DataLayer) -> DataLayer {
    if data.is_definitely_homogenous() {
        return data.copy();
    }
    let mut owned = data.clone();
    let input = owned.get_data().to_vec();
    let mut output = vec![0u8; 2048];
    for i in 0..16 {
        output[i * 128..i * 128 + 128].copy_from_slice(&input[0..128]);
    }
    DataLayer::from_data(output)
}
