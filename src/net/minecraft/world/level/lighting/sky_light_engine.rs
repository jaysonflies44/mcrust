//! Port of `net/minecraft/world/level/lighting/SkyLightEngine` —
//! C4, TESTED_PARTIAL.
//!
//! Decompiled individually + bytecode-checked 2026-12-30.
//! REMOVE_TOP_SKY_SOURCE_ENTRY=decreaseAllDirections(15),
//! REMOVE_SKY_SOURCE_ENTRY=decreaseSkipOneDirection(15, UP),
//! ADD_SKY_SOURCE_ENTRY=increaseSkipOneDirection(15, false, UP).
//! checkNode: refresh column sources (removeSourcesBelow /
//! addSourcesAbove against ChunkSkyLightSources lowestSourceY),
//! then source cells re-add, non-source cells clear + decrease or
//! pull in. propagateIncrease/Decrease mirror block light plus
//! propagateFromEmptySections for light-only section columns at
//! chunk borders. setLightEnabled fills 15 into empty layers of
//! fully-source sections. propagateLightSources writes source
//! columns top-down with neighbour-aware increase entries.
//! emptyChunkSources = sources for an all-air chunk (lowest source
//! below world) used when a neighbour chunk is absent.

use super::chunk_sky_light_sources::ChunkSkyLightSources;
use super::layer_light_event_listener::LayerLightEventListener;
use super::light_engine::{
    is_empty_shape, pull_light_in_entry, shape_occludes, LightEngine, PROPAGATION_DIRECTIONS,
};
use super::light_engine__queue_entry as queue_entry;
use super::light_event_listener::LightEventListener;
use super::sky_light_section_storage::SkyLightSectionStorage;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::chunk::data_layer::DataLayer;
use crate::net::minecraft::world::level::chunk::light_chunk::LightChunk;
use crate::net::minecraft::world::level::chunk::light_chunk_getter::LightChunkGetter;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::level_height_accessor::LevelHeightAccessorImpl;

fn remove_top_sky_source_entry() -> i64 {
    queue_entry::decrease_all_directions(15)
}
fn remove_sky_source_entry() -> i64 {
    queue_entry::decrease_skip_one_direction(15, Direction::Up)
}
fn add_sky_source_entry() -> i64 {
    queue_entry::increase_skip_one_direction(15, false, Direction::Up)
}

#[derive(Clone, Debug)]
pub struct SkyLightEngine {
    pub engine: LightEngine,
    empty_chunk_sources: ChunkSkyLightSources,
}

impl SkyLightEngine {
    pub fn new(
        level: LevelHeightAccessorImpl,
        bedrock_state: BlockState,
        air_state: BlockState,
    ) -> Self {
        Self::with_storage(
            SkyLightSectionStorage::new(),
            level,
            bedrock_state,
            air_state,
        )
    }

    pub fn with_storage(
        storage: SkyLightSectionStorage,
        level: LevelHeightAccessorImpl,
        bedrock_state: BlockState,
        air_state: BlockState,
    ) -> Self {
        Self {
            engine: LightEngine::new(storage.base, bedrock_state, air_state),
            empty_chunk_sources: ChunkSkyLightSources::new(level),
        }
    }
}

fn is_source_level(value: i32) -> bool {
    value == 15
}

fn get_lowest_source_y(
    chunk_source: &dyn LightChunkGetter,
    x: i32,
    z: i32,
    default_value: i32,
) -> i32 {
    match chunk_source.get_chunk_for_lighting(
        SectionPos::block_to_section_coord(x),
        SectionPos::block_to_section_coord(z),
    ) {
        None => default_value,
        Some(chunk) => chunk.get_sky_light_sources().get_lowest_source_y(
            SectionPos::section_relative(x),
            SectionPos::section_relative(z),
        ),
    }
}

fn check_node(engine: &mut LightEngine, chunk_source: &dyn LightChunkGetter, block_node: i64) {
    let x = BlockPos::get_x_long(block_node);
    let y = BlockPos::get_y_long(block_node);
    let z = BlockPos::get_z_long(block_node);
    let section_node = SectionPos::block_to_section(block_node);
    let lowest_source_y = if engine.storage.light_on_in_section(section_node) {
        get_lowest_source_y(chunk_source, x, z, i32::MAX)
    } else {
        i32::MAX
    };
    if lowest_source_y != i32::MAX {
        update_sources_in_column(engine, chunk_source, x, z, lowest_source_y);
    }
    if engine.storage.storing_light_for_section(section_node) {
        let is_source = y >= lowest_source_y;
        if is_source {
            engine.enqueue_decrease(block_node, remove_sky_source_entry());
            engine.enqueue_increase(block_node, add_sky_source_entry());
        } else {
            let old_level = engine.storage.get_stored_level(block_node);
            if old_level > 0 {
                engine.storage.set_stored_level(block_node, 0);
                engine
                    .enqueue_decrease(block_node, queue_entry::decrease_all_directions(old_level));
            } else {
                engine.enqueue_decrease(block_node, pull_light_in_entry());
            }
        }
    }
}

fn update_sources_in_column(
    engine: &mut LightEngine,
    chunk_source: &dyn LightChunkGetter,
    x: i32,
    z: i32,
    lowest_source_y: i32,
) {
    let world_bottom_y = SectionPos::section_to_block_coord(engine.storage.get_bottom_section_y());
    remove_sources_below(engine, x, z, lowest_source_y, world_bottom_y);
    add_sources_above(engine, chunk_source, x, z, lowest_source_y, world_bottom_y);
}

fn remove_sources_below(
    engine: &mut LightEngine,
    x: i32,
    z: i32,
    lowest_source_y: i32,
    world_bottom_y: i32,
) {
    if lowest_source_y > world_bottom_y {
        let section_x = SectionPos::block_to_section_coord(x);
        let section_z = SectionPos::block_to_section_coord(z);
        let start_y = lowest_source_y - 1;
        let mut section_y = SectionPos::block_to_section_coord(start_y);
        while engine.storage.has_light_data_at_or_below(section_y) {
            if engine
                .storage
                .storing_light_for_section(SectionPos::as_long_xyz(section_x, section_y, section_z))
            {
                let section_bottom_y = SectionPos::section_to_block_coord(section_y);
                let section_top_y = section_bottom_y + 15;
                let mut y = section_top_y.min(start_y);
                while y >= section_bottom_y {
                    let block_node = BlockPos::as_long_xyz(x, y, z);
                    if !is_source_level(engine.storage.get_stored_level(block_node)) {
                        return;
                    }
                    engine.storage.set_stored_level(block_node, 0);
                    engine.enqueue_decrease(
                        block_node,
                        if y == lowest_source_y - 1 {
                            remove_top_sky_source_entry()
                        } else {
                            remove_sky_source_entry()
                        },
                    );
                    y -= 1;
                }
            }
            section_y -= 1;
        }
    }
}

fn add_sources_above(
    engine: &mut LightEngine,
    chunk_source: &dyn LightChunkGetter,
    x: i32,
    z: i32,
    lowest_source_y: i32,
    world_bottom_y: i32,
) {
    let section_x = SectionPos::block_to_section_coord(x);
    let section_z = SectionPos::block_to_section_coord(z);
    let neighbor_lowest_source_y = get_lowest_source_y(chunk_source, x - 1, z, i32::MIN)
        .max(get_lowest_source_y(chunk_source, x + 1, z, i32::MIN))
        .max(get_lowest_source_y(chunk_source, x, z - 1, i32::MIN))
        .max(get_lowest_source_y(chunk_source, x, z + 1, i32::MIN));
    let start_y = lowest_source_y.max(world_bottom_y);
    let mut section_node = SectionPos::as_long_xyz(
        section_x,
        SectionPos::block_to_section_coord(start_y),
        section_z,
    );
    while !engine.storage.is_above_data(section_node) {
        if engine.storage.storing_light_for_section(section_node) {
            let section_bottom_y =
                SectionPos::section_to_block_coord(SectionPos::y_long(section_node));
            let section_top_y = section_bottom_y + 15;
            let mut y = section_bottom_y.max(start_y);
            while y <= section_top_y {
                let block_node = BlockPos::as_long_xyz(x, y, z);
                if is_source_level(engine.storage.get_stored_level(block_node)) {
                    return;
                }
                engine.storage.set_stored_level(block_node, 15);
                if y < neighbor_lowest_source_y || y == lowest_source_y {
                    engine.enqueue_increase(block_node, add_sky_source_entry());
                }
                y += 1;
            }
        }
        section_node = SectionPos::offset_long(section_node, Direction::Up);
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
    let empty_sections_below = count_empty_sections_below_if_at_border(engine, from_node);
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
                            propagate_from_empty_sections(
                                engine,
                                to_node,
                                direction,
                                new_to_level,
                                true,
                                empty_sections_below,
                            );
                        }
                    }
                }
            }
        }
    }
}

fn propagate_decrease(
    engine: &mut LightEngine,
    _chunk_source: &dyn LightChunkGetter,
    from_node: i64,
    decrease_data: i64,
) {
    let empty_sections_below = count_empty_sections_below_if_at_border(engine, from_node);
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
                        engine.storage.set_stored_level(to_node, 0);
                        engine.enqueue_decrease(
                            to_node,
                            queue_entry::decrease_skip_one_direction(
                                to_level,
                                direction.get_opposite(),
                            ),
                        );
                        propagate_from_empty_sections(
                            engine,
                            to_node,
                            direction,
                            to_level,
                            false,
                            empty_sections_below,
                        );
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

fn count_empty_sections_below_if_at_border(engine: &mut LightEngine, block_node: i64) -> i32 {
    let y = BlockPos::get_y_long(block_node);
    if SectionPos::section_relative(y) != 0 {
        return 0;
    }
    let x = BlockPos::get_x_long(block_node);
    let z = BlockPos::get_z_long(block_node);
    let local_x = SectionPos::section_relative(x);
    let local_z = SectionPos::section_relative(z);
    if local_x != 0 && local_x != 15 && local_z != 0 && local_z != 15 {
        return 0;
    }
    let section_x = SectionPos::block_to_section_coord(x);
    let section_y = SectionPos::block_to_section_coord(y);
    let section_z = SectionPos::block_to_section_coord(z);
    let mut empty_sections_below = 0;
    while !engine
        .storage
        .storing_light_for_section(SectionPos::as_long_xyz(
            section_x,
            section_y - empty_sections_below - 1,
            section_z,
        ))
        && engine
            .storage
            .has_light_data_at_or_below(section_y - empty_sections_below - 1)
    {
        empty_sections_below += 1;
    }
    empty_sections_below
}

fn propagate_from_empty_sections(
    engine: &mut LightEngine,
    to_node: i64,
    propagation_direction: Direction,
    to_level: i32,
    increase: bool,
    empty_sections_below: i32,
) {
    if empty_sections_below != 0 {
        let x = BlockPos::get_x_long(to_node);
        let z = BlockPos::get_z_long(to_node);
        if crossed_section_edge(
            propagation_direction,
            SectionPos::section_relative(x),
            SectionPos::section_relative(z),
        ) {
            let y = BlockPos::get_y_long(to_node);
            let section_x = SectionPos::block_to_section_coord(x);
            let section_z = SectionPos::block_to_section_coord(z);
            let mut section_y = SectionPos::block_to_section_coord(y) - 1;
            let bottom_section_y = section_y - empty_sections_below + 1;
            while section_y >= bottom_section_y {
                if !engine
                    .storage
                    .storing_light_for_section(SectionPos::as_long_xyz(
                        section_x, section_y, section_z,
                    ))
                {
                    section_y -= 1;
                } else {
                    let section_min_y = SectionPos::section_to_block_coord(section_y);
                    for local_y in (0..16).rev() {
                        let block_node = BlockPos::as_long_xyz(x, section_min_y + local_y, z);
                        if increase {
                            engine.storage.set_stored_level(block_node, to_level);
                            if to_level > 1 {
                                engine.enqueue_increase(
                                    block_node,
                                    queue_entry::increase_skip_one_direction(
                                        to_level,
                                        true,
                                        propagation_direction.get_opposite(),
                                    ),
                                );
                            }
                        } else {
                            engine.storage.set_stored_level(block_node, 0);
                            engine.enqueue_decrease(
                                block_node,
                                queue_entry::decrease_skip_one_direction(
                                    to_level,
                                    propagation_direction.get_opposite(),
                                ),
                            );
                        }
                    }
                    section_y -= 1;
                }
            }
        }
    }
}

fn crossed_section_edge(propagation_direction: Direction, x: i32, z: i32) -> bool {
    match propagation_direction {
        Direction::North => z == 15,
        Direction::South => z == 0,
        Direction::West => x == 15,
        Direction::East => x == 0,
        _ => false,
    }
}

impl LightEventListener for SkyLightEngine {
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
        // OG SkyLightEngine.setLightEnabled needs the chunk source
        // for sources; the fill-15 pass runs in
        // set_light_enabled_with_source (adaptation).
    }

    fn propagate_light_sources(&mut self, pos: ChunkPos, chunk_source: &dyn LightChunkGetter) {
        let zero_node = SectionPos::get_zero_node_xz(pos.x(), pos.z());
        self.engine.storage.set_light_enabled(zero_node, true);
        let sources =
            chunk_sources_or_empty(chunk_source, &self.empty_chunk_sources, pos.x(), pos.z());
        let north_sources = chunk_sources_or_empty(
            chunk_source,
            &self.empty_chunk_sources,
            pos.x(),
            pos.z() - 1,
        );
        let south_sources = chunk_sources_or_empty(
            chunk_source,
            &self.empty_chunk_sources,
            pos.x(),
            pos.z() + 1,
        );
        let west_sources = chunk_sources_or_empty(
            chunk_source,
            &self.empty_chunk_sources,
            pos.x() - 1,
            pos.z(),
        );
        let east_sources = chunk_sources_or_empty(
            chunk_source,
            &self.empty_chunk_sources,
            pos.x() + 1,
            pos.z(),
        );
        let top_section_y = self.engine.storage.get_top_section_y(zero_node);
        let bottom_section_y = self.engine.storage.get_bottom_section_y();
        let section_min_x = SectionPos::section_to_block_coord(pos.x());
        let section_min_z = SectionPos::section_to_block_coord(pos.z());
        let mut section_y = top_section_y - 1;
        while section_y >= bottom_section_y {
            let section_node = SectionPos::as_long_xyz(pos.x(), section_y, pos.z());
            if self
                .engine
                .storage
                .storing_light_for_section_ref(section_node)
            {
                let section_min_y = SectionPos::section_to_block_coord(section_y);
                let section_max_y = section_min_y + 15;
                let mut sources_below = false;
                let mut increases = Vec::new();
                {
                    let data_layer = self
                        .engine
                        .storage
                        .get_data_layer_to_write(section_node)
                        .expect("storing checked");
                    for z in 0..16 {
                        for x in 0..16 {
                            let lowest_source_y = sources.get_lowest_source_y(x, z);
                            if lowest_source_y <= section_max_y {
                                let north_lowest = if z == 0 {
                                    north_sources.get_lowest_source_y(x, 15)
                                } else {
                                    sources.get_lowest_source_y(x, z - 1)
                                };
                                let south_lowest = if z == 15 {
                                    south_sources.get_lowest_source_y(x, 0)
                                } else {
                                    sources.get_lowest_source_y(x, z + 1)
                                };
                                let west_lowest = if x == 0 {
                                    west_sources.get_lowest_source_y(15, z)
                                } else {
                                    sources.get_lowest_source_y(x - 1, z)
                                };
                                let east_lowest = if x == 15 {
                                    east_sources.get_lowest_source_y(0, z)
                                } else {
                                    sources.get_lowest_source_y(x + 1, z)
                                };
                                let neighbor_lowest = north_lowest
                                    .max(south_lowest)
                                    .max(west_lowest)
                                    .max(east_lowest);
                                let mut y = section_max_y;
                                while y >= section_min_y.max(lowest_source_y) {
                                    data_layer.set(x, SectionPos::section_relative(y), z, 15);
                                    if y == lowest_source_y || y < neighbor_lowest {
                                        increases.push((
                                            BlockPos::as_long_xyz(
                                                section_min_x + x,
                                                y,
                                                section_min_z + z,
                                            ),
                                            queue_entry::increase_sky_source_in_directions(
                                                y == lowest_source_y,
                                                y < north_lowest,
                                                y < south_lowest,
                                                y < west_lowest,
                                                y < east_lowest,
                                            ),
                                        ));
                                    }
                                    y -= 1;
                                }
                                if lowest_source_y < section_min_y {
                                    sources_below = true;
                                }
                            }
                        }
                    }
                }
                for (node, data) in increases {
                    self.engine.enqueue_increase(node, data);
                }
                if !sources_below {
                    break;
                }
            }
            section_y -= 1;
        }
    }
}

fn chunk_sources_or_empty(
    chunk_source: &dyn LightChunkGetter,
    empty: &ChunkSkyLightSources,
    chunk_x: i32,
    chunk_z: i32,
) -> ChunkSkyLightSources {
    match chunk_source.get_chunk_for_lighting(chunk_x, chunk_z) {
        Some(chunk) => chunk.get_sky_light_sources().clone(),
        None => empty.clone(),
    }
}

impl SkyLightEngine {
    /// OG setLightEnabled fill-15 pass (needs chunk source).
    pub fn set_light_enabled_with_source(
        &mut self,
        pos: ChunkPos,
        enable: bool,
        chunk_source: &dyn LightChunkGetter,
    ) {
        self.engine.set_light_enabled(pos, enable);
        if enable {
            let sources =
                chunk_sources_or_empty(chunk_source, &self.empty_chunk_sources, pos.x(), pos.z());
            let highest_non_source_y = sources.get_highest_lowest_source_y() - 1;
            let lowest_fully_source_section_y =
                SectionPos::block_to_section_coord(highest_non_source_y) + 1;
            let zero_node = SectionPos::get_zero_node_xz(pos.x(), pos.z());
            let top_section_y = self.engine.storage.get_top_section_y(zero_node);
            let bottom_section_y = self
                .engine
                .storage
                .get_bottom_section_y()
                .max(lowest_fully_source_section_y);
            let mut section_y = top_section_y - 1;
            while section_y >= bottom_section_y {
                let section_node = SectionPos::as_long_xyz(pos.x(), section_y, pos.z());
                if let Some(data_layer) = self.engine.storage.get_data_layer_to_write(section_node)
                {
                    if data_layer.is_empty() {
                        data_layer.fill(15);
                    }
                }
                section_y -= 1;
            }
        }
    }
}

impl LayerLightEventListener for SkyLightEngine {
    fn get_data_layer_data(&self, pos: SectionPos) -> Option<DataLayer> {
        self.engine.get_data_layer_data(pos)
    }

    fn get_light_value(&self, pos: BlockPos) -> i32 {
        self.engine.get_light_value(pos)
    }
}
