//! Port of `net/minecraft/world/level/lighting/BlockLightEngine`
//! — C4, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. checkNode: emission vs stored level (decrease all
//! directions from old level, or PULL_LIGHT_IN_ENTRY), then
//! increase-from-emission when emission > 0. propagateIncrease:
//! newToLevel = fromLevel - opacity(toState), enqueue skip-opposite
//! when > 1. propagateDecrease: clear neighbours at/below
//! oldFromLevel-1 (requeue their emission), else pull light back
//! in from brighter neighbours. getEmission is 0 unless light is
//! enabled in the section. propagateLightSources enables the
//! column and enqueues every findBlockLightSources emission.
//! Starter set emission is all 0 (verified C4), so block light is
//! 0 until an emissive block lands; algorithm is complete.

use super::block_light_section_storage::BlockLightSectionStorage;
use super::layer_light_event_listener::LayerLightEventListener;
use super::light_engine::{
    is_empty_shape, pull_light_in_entry, shape_occludes, LightEngine, PROPAGATION_DIRECTIONS,
};
use super::light_engine__queue_entry as queue_entry;
use super::light_event_listener::LightEventListener;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::chunk::data_layer::DataLayer;
use crate::net::minecraft::world::level::chunk::light_chunk::LightChunk;
use crate::net::minecraft::world::level::chunk::light_chunk_getter::LightChunkGetter;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;

#[derive(Clone, Debug)]
pub struct BlockLightEngine {
    pub engine: LightEngine,
}

impl BlockLightEngine {
    pub fn new(bedrock_state: BlockState, air_state: BlockState) -> Self {
        Self::with_storage(BlockLightSectionStorage::new(), bedrock_state, air_state)
    }

    pub fn with_storage(
        storage: BlockLightSectionStorage,
        bedrock_state: BlockState,
        air_state: BlockState,
    ) -> Self {
        Self {
            engine: LightEngine::new(storage.base, bedrock_state, air_state),
        }
    }
}

fn get_emission(engine: &LightEngine, block_node: i64, state: &BlockState) -> i32 {
    let emission = state.get_light_emission();
    if emission > 0
        && engine
            .storage
            .light_on_in_section(SectionPos::block_to_section(block_node))
    {
        emission
    } else {
        0
    }
}

fn check_node(engine: &mut LightEngine, chunk_source: &dyn LightChunkGetter, block_node: i64) {
    let section_node = SectionPos::block_to_section(block_node);
    if engine.storage.storing_light_for_section(section_node) {
        let state = engine.get_state(chunk_source, BlockPos::of(block_node));
        let light_emission = get_emission(engine, block_node, &state);
        let old_level = engine.storage.get_stored_level(block_node);
        if light_emission < old_level {
            engine.storage.set_stored_level(block_node, 0);
            engine.enqueue_decrease(block_node, queue_entry::decrease_all_directions(old_level));
        } else {
            engine.enqueue_decrease(block_node, pull_light_in_entry());
        }
        if light_emission > 0 {
            engine.enqueue_increase(
                block_node,
                queue_entry::increase_light_from_emission(light_emission, is_empty_shape(&state)),
            );
        }
    }
}

fn propagate_increase(
    engine: &mut LightEngine,
    chunk_source: &dyn LightChunkGetter,
    from_node: i64,
    increase_data: i64,
    from_level: i32,
) {
    let mut from_state: Option<BlockState> = None;
    for direction in PROPAGATION_DIRECTIONS {
        if queue_entry::should_propagate_in_direction(increase_data, direction) {
            let to_node = BlockPos::offset_long(from_node, direction);
            if engine
                .storage
                .storing_light_for_section(SectionPos::block_to_section(to_node))
            {
                let to_level = engine.storage.get_stored_level(to_node);
                let max_possible_new_to_level = from_level - 1;
                if max_possible_new_to_level > to_level {
                    let to_state = engine.get_state(chunk_source, BlockPos::of(to_node));
                    let new_to_level = from_level - engine.get_opacity(&to_state);
                    if new_to_level > to_level {
                        if from_state.is_none() {
                            from_state = Some(if queue_entry::is_from_empty_shape(increase_data) {
                                engine.air_state().clone()
                            } else {
                                engine.get_state(chunk_source, BlockPos::of(from_node))
                            });
                        }
                        if !shape_occludes(
                            from_state.as_ref().expect("resolved"),
                            &to_state,
                            direction,
                        ) {
                            engine.storage.set_stored_level(to_node, new_to_level);
                            if new_to_level > 1 {
                                engine.enqueue_increase(
                                    to_node,
                                    queue_entry::increase_skip_one_direction(
                                        new_to_level,
                                        is_empty_shape(&to_state),
                                        direction.get_opposite(),
                                    ),
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

fn propagate_decrease(
    engine: &mut LightEngine,
    chunk_source: &dyn LightChunkGetter,
    from_node: i64,
    decrease_data: i64,
) {
    let old_from_level = queue_entry::get_from_level(decrease_data);
    for direction in PROPAGATION_DIRECTIONS {
        if queue_entry::should_propagate_in_direction(decrease_data, direction) {
            let to_node = BlockPos::offset_long(from_node, direction);
            if engine
                .storage
                .storing_light_for_section(SectionPos::block_to_section(to_node))
            {
                let to_level = engine.storage.get_stored_level(to_node);
                if to_level != 0 {
                    if to_level < old_from_level {
                        // OG: toLevel <= oldFromLevel - 1
                        let to_state = engine.get_state(chunk_source, BlockPos::of(to_node));
                        let to_emission = get_emission(engine, to_node, &to_state);
                        engine.storage.set_stored_level(to_node, 0);
                        if to_emission < to_level {
                            engine.enqueue_decrease(
                                to_node,
                                queue_entry::decrease_skip_one_direction(
                                    to_level,
                                    direction.get_opposite(),
                                ),
                            );
                        }
                        if to_emission > 0 {
                            engine.enqueue_increase(
                                to_node,
                                queue_entry::increase_light_from_emission(
                                    to_emission,
                                    is_empty_shape(&to_state),
                                ),
                            );
                        }
                    } else {
                        engine.enqueue_increase(
                            to_node,
                            queue_entry::increase_only_one_direction(
                                to_level,
                                false,
                                direction.get_opposite(),
                            ),
                        );
                    }
                }
            }
        }
    }
}

impl LightEventListener for BlockLightEngine {
    fn check_block(&mut self, pos: BlockPos) {
        self.engine.check_block(pos);
    }

    fn has_light_work(&self) -> bool {
        self.engine.has_light_work()
    }

    fn run_light_updates(&mut self, chunk_source: &dyn LightChunkGetter) -> i32 {
        self.engine.run_light_updates(
            chunk_source,
            &mut check_node,
            &mut propagate_increase,
            &mut propagate_decrease,
        )
    }

    fn update_section_status(&mut self, pos: SectionPos, section_empty: bool) {
        self.engine.update_section_status(pos, section_empty);
    }

    fn set_light_enabled(&mut self, pos: ChunkPos, enable: bool) {
        self.engine.set_light_enabled(pos, enable);
    }

    fn propagate_light_sources(&mut self, pos: ChunkPos, chunk_source: &dyn LightChunkGetter) {
        self.set_light_enabled(pos, true);
        if let Some(chunk) = chunk_source.get_chunk_for_lighting(pos.x(), pos.z()) {
            let mut sources = Vec::new();
            chunk.find_block_light_sources(&mut |light_pos, state| {
                sources.push((light_pos, state.clone()));
            });
            for (light_pos, state) in sources {
                let light_emission = state.get_light_emission();
                self.engine.enqueue_increase(
                    light_pos.as_long(),
                    queue_entry::increase_light_from_emission(
                        light_emission,
                        is_empty_shape(&state),
                    ),
                );
            }
        }
    }
}

impl LayerLightEventListener for BlockLightEngine {
    fn get_data_layer_data(&self, pos: SectionPos) -> Option<DataLayer> {
        self.engine.get_data_layer_data(pos)
    }

    fn get_light_value(&self, pos: BlockPos) -> i32 {
        self.engine.get_light_value(pos)
    }
}
