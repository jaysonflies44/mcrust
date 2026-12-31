//! Port of `net/minecraft/world/level/lighting/LightEngine` — C4,
//! TESTED_PARTIAL.
//!
//! Decompiled individually + bytecode-checked 2026-12-30. Note:
//! 26.4.1 LightEngine is queue-based (blockNodesToCheck set +
//! decrease/increase FIFO queues of node/entry pairs), NOT a
//! DynamicGraphMinFixedPoint subclass (that now serves chunk
//! tracking). MAX_LEVEL=15, MIN_OPACITY=1,
//! PULL_LIGHT_IN_ENTRY=decreaseAllDirections(1),
//! MIN_QUEUE_SIZE=512, PROPAGATION_DIRECTIONS=Direction.values()
//! (DOWN, UP, NORTH, SOUTH, WEST, EAST), 2-entry chunk cache.
//! runLightUpdates: checkNode every queued block, propagate
//! decreases then increases, clear chunk cache,
//! markNewInconsistencies, swapSectionMap; returns queue entries
//! processed. getState: missing chunk -> bedrock default state.
//! getOpacity = max(1, lightDampening). Shape occlusion: starter
//! states never useShapeForLightOcclusion, so isEmptyShape is true
//! for the whole starter set and shapeOccludes is false;
//! getLightDampeningInto merged-face 16 path needs VoxelShape
//! (deferred, recorded).
//!
//! Adaptations: chunkSource passed per call instead of stored;
//! queues are VecDeque pairs (fastutil FIFO order preserved);
//! blockNodesToCheck iteration order is insertion order
//! (LongOpenHashSet order unspecified in OG); bedrock/air default
//! states are supplied by the caller (registry-resolved) instead
//! of Blocks.* statics.

use std::collections::{HashSet, VecDeque};

use super::layer_light_section_storage::LayerLightSectionStorage;
use super::light_engine__queue_entry as queue_entry;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::chunk::data_layer::DataLayer;
use crate::net::minecraft::world::level::chunk::light_chunk_getter::LightChunkGetter;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;

pub const MAX_LEVEL: i32 = 15;
pub const MIN_OPACITY: i32 = 1;
pub const MIN_QUEUE_SIZE: i32 = 512;
pub const PROPAGATION_DIRECTIONS: [Direction; 6] = Direction::VALUES;

pub fn pull_light_in_entry() -> i64 {
    queue_entry::decrease_all_directions(1)
}

pub fn has_different_light_properties(old_state: &BlockState, new_state: &BlockState) -> bool {
    if new_state == old_state {
        false
    } else {
        new_state.get_light_dampening() != old_state.get_light_dampening()
            || new_state.get_light_emission() != old_state.get_light_emission()
            || new_state.use_shape_for_light_occlusion()
            || old_state.use_shape_for_light_occlusion()
    }
}

pub fn is_empty_shape(state: &BlockState) -> bool {
    !state.can_occlude() || !state.use_shape_for_light_occlusion()
}

/// getLightDampeningInto: both empty shapes -> simpleOpacity;
/// merged face occludes -> 16 (shape path deferred: starter set
/// is always empty-shape, so simpleOpacity is exact there).
pub fn get_light_dampening_into(
    from_state: &BlockState,
    to_state: &BlockState,
    _direction: Direction,
    simple_opacity: i32,
) -> i32 {
    if is_empty_shape(from_state) && is_empty_shape(to_state) {
        return simple_opacity;
    }
    // Shapes.mergedFaceOccludes deferred with VoxelShape (Phase 5
    // shapes); unreachable for the starter set.
    simple_opacity
}

pub fn shape_occludes(
    from_state: &BlockState,
    to_state: &BlockState,
    _direction: Direction,
) -> bool {
    // Shapes.faceShapeOccludes(empty, empty) = false; non-empty
    // occlusion shapes deferred with VoxelShape.
    let _ = (from_state, to_state);
    false
}

#[derive(Clone, Debug)]
pub struct LightEngine {
    pub storage: LayerLightSectionStorage,
    block_nodes_to_check: Vec<i64>,
    block_nodes_set: HashSet<i64>,
    decrease_queue: VecDeque<(i64, i64)>,
    increase_queue: VecDeque<(i64, i64)>,
    last_chunk_pos: [i64; 2],
    bedrock_state: BlockState,
    air_state: BlockState,
}

impl LightEngine {
    pub fn new(
        storage: LayerLightSectionStorage,
        bedrock_state: BlockState,
        air_state: BlockState,
    ) -> Self {
        let mut engine = Self {
            storage,
            block_nodes_to_check: Vec::new(),
            block_nodes_set: HashSet::new(),
            decrease_queue: VecDeque::new(),
            increase_queue: VecDeque::new(),
            last_chunk_pos: [0; 2],
            bedrock_state,
            air_state,
        };
        engine.clear_chunk_cache();
        engine
    }

    pub fn air_state(&self) -> &BlockState {
        &self.air_state
    }

    pub fn get_state(&self, chunk_source: &dyn LightChunkGetter, pos: BlockPos) -> BlockState {
        let chunk_x = SectionPos::block_to_section_coord(pos.get_x());
        let chunk_z = SectionPos::block_to_section_coord(pos.get_z());
        match chunk_source.get_chunk_for_lighting(chunk_x, chunk_z) {
            None => self.bedrock_state.clone(),
            Some(chunk) => chunk.get_block_state(pos),
        }
    }

    pub fn get_opacity(&self, state: &BlockState) -> i32 {
        MIN_OPACITY.max(state.get_light_dampening())
    }

    fn clear_chunk_cache(&mut self) {
        self.last_chunk_pos = [ChunkPos::INVALID_CHUNK_POS; 2];
    }

    pub fn check_block(&mut self, pos: BlockPos) {
        let node = pos.as_long();
        if self.block_nodes_set.insert(node) {
            self.block_nodes_to_check.push(node);
        }
    }

    pub fn queue_section_data(&mut self, pos: i64, data: Option<DataLayer>) {
        self.storage.queue_section_data(pos, data);
    }

    pub fn retain_data(&mut self, pos: ChunkPos, retain: bool) {
        self.storage
            .retain_data(SectionPos::get_zero_node_xz(pos.x(), pos.z()), retain);
    }

    pub fn update_section_status(&mut self, pos: SectionPos, section_empty: bool) {
        self.storage
            .update_section_status(pos.as_long(), section_empty);
    }

    pub fn set_light_enabled(&mut self, pos: ChunkPos, enable: bool) {
        self.storage
            .set_light_enabled(SectionPos::get_zero_node_xz(pos.x(), pos.z()), enable);
    }

    /// OG runLightUpdates with subclass checkNode/propagate hooks
    /// supplied by Block/SkyLightEngine.
    #[allow(clippy::type_complexity)] // OG subclass hook signature
    pub fn run_light_updates(
        &mut self,
        chunk_source: &dyn LightChunkGetter,
        check_node: &mut dyn FnMut(&mut LightEngine, &dyn LightChunkGetter, i64),
        propagate_increase: &mut dyn FnMut(&mut LightEngine, &dyn LightChunkGetter, i64, i64, i32),
        propagate_decrease: &mut dyn FnMut(&mut LightEngine, &dyn LightChunkGetter, i64, i64),
    ) -> i32 {
        let nodes = std::mem::take(&mut self.block_nodes_to_check);
        self.block_nodes_set.clear();
        for node in nodes {
            check_node(self, chunk_source, node);
        }
        let mut count = 0;
        count += self.propagate_decreases(chunk_source, propagate_decrease);
        count += self.propagate_increases(chunk_source, propagate_increase);
        self.clear_chunk_cache();
        self.storage.mark_new_inconsistencies();
        self.storage.swap_section_map(chunk_source);
        count
    }

    #[allow(clippy::type_complexity)] // OG subclass hook signature
    fn propagate_increases(
        &mut self,
        chunk_source: &dyn LightChunkGetter,
        propagate_increase: &mut dyn FnMut(&mut LightEngine, &dyn LightChunkGetter, i64, i64, i32),
    ) -> i32 {
        let mut count = 0;
        while let Some((from_node, increase_data)) = self.increase_queue.pop_front() {
            count += 1;
            let mut from_level = self.storage.get_stored_level(from_node);
            let from_target_level = queue_entry::get_from_level(increase_data);
            if queue_entry::is_increase_from_emission(increase_data)
                && from_level < from_target_level
            {
                self.storage.set_stored_level(from_node, from_target_level);
                from_level = from_target_level;
            }
            if from_level == from_target_level {
                propagate_increase(self, chunk_source, from_node, increase_data, from_level);
            }
        }
        count
    }

    fn propagate_decreases(
        &mut self,
        chunk_source: &dyn LightChunkGetter,
        propagate_decrease: &mut dyn FnMut(&mut LightEngine, &dyn LightChunkGetter, i64, i64),
    ) -> i32 {
        let mut count = 0;
        while let Some((from_node, decrease_data)) = self.decrease_queue.pop_front() {
            count += 1;
            propagate_decrease(self, chunk_source, from_node, decrease_data);
        }
        count
    }

    pub fn enqueue_decrease(&mut self, from_node: i64, decrease_data: i64) {
        self.decrease_queue.push_back((from_node, decrease_data));
    }

    pub fn enqueue_increase(&mut self, from_node: i64, increase_data: i64) {
        self.increase_queue.push_back((from_node, increase_data));
    }

    pub fn has_light_work(&self) -> bool {
        self.storage.has_inconsistencies()
            || !self.block_nodes_to_check.is_empty()
            || !self.decrease_queue.is_empty()
            || !self.increase_queue.is_empty()
    }

    pub fn get_data_layer_data(&self, pos: SectionPos) -> Option<DataLayer> {
        self.storage.get_data_layer_data(pos.as_long())
    }

    pub fn get_light_value(&self, pos: BlockPos) -> i32 {
        self.storage.get_light_value(pos.as_long())
    }

    pub fn get_debug_data(&self, section_node: i64) -> &'static str {
        self.storage.get_debug_section_type(section_node).display()
    }
}
