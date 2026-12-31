//! Port of `net/minecraft/world/level/lighting/LevelLightEngine`
//! — C4, TESTED_PARTIAL.
//!
//! Decompiled individually + bytecode-checked 2026-12-30.
//! LIGHT_SECTION_PADDING=1; block/sky engines created per
//! hasBlockLight/hasSkyLight (overworld dimension_type JSON:
//! has_skylight true); EMPTY = no engines, height (0,0).
//! runLightUpdates runs block then sky. getRawBrightness =
//! max(block, sky - skyDampen). getLightSectionCount =
//! sectionsCount + 2, minLightSection = minSectionY - 1.
//!
//! Integration (playable area, C4): light_area fills sky sources,
//! reports every section status incl. padding sections, enables
//! light, propagates sources and runs updates to quiescence for a
//! square of chunks; on_block_changed mirrors LevelChunk.
//! setBlockState's light half (section emptiness change ->
//! updateSectionStatus; hasDifferentLightProperties ->
//! skyLightSources.update + checkBlock) for C7 break/place.
//! Exact OG chunk-load call order lives in ChunkMap (deferred);
//! the sequence here produces the same fixed point, verified by
//! tests/c4_lighting.rs. G7 adds light_chunk / unload_chunk for
//! streaming: load = light_area radius 0 against the already
//! lit neighbours; unload (chunk already removed from the map)
//! marks every section empty, disables the column, clears the
//! retain flag and runs updates so border light in retained
//! chunks falls back instead of leaking stale data.

use super::block_light_engine::BlockLightEngine;
use super::layer_light_event_listener::{DummyLightLayerEventListener, LayerLightEventListener};
use super::light_engine::has_different_light_properties;
use super::light_event_listener::LightEventListener;
use super::sky_light_engine::SkyLightEngine;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::chunk::data_layer::DataLayer;
use crate::net::minecraft::world::level::chunk::light_chunk_getter::{
    LightChunkGetter, LightChunks,
};
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::level_height_accessor::{
    LevelHeightAccessor, LevelHeightAccessorImpl,
};
use crate::net::minecraft::world::level::light_layer::LightLayer;

pub const LIGHT_SECTION_PADDING: i32 = 1;

#[derive(Clone, Debug)]
pub struct LevelLightEngine {
    level_height_accessor: LevelHeightAccessorImpl,
    block_engine: Option<BlockLightEngine>,
    sky_engine: Option<SkyLightEngine>,
}

impl LevelLightEngine {
    pub fn new(
        level_height_accessor: LevelHeightAccessorImpl,
        has_block_light: bool,
        has_sky_light: bool,
        bedrock_state: BlockState,
        air_state: BlockState,
    ) -> Self {
        Self {
            level_height_accessor,
            block_engine: if has_block_light {
                Some(BlockLightEngine::new(
                    bedrock_state.clone(),
                    air_state.clone(),
                ))
            } else {
                None
            },
            sky_engine: if has_sky_light {
                Some(SkyLightEngine::new(
                    level_height_accessor,
                    bedrock_state,
                    air_state,
                ))
            } else {
                None
            },
        }
    }

    /// LevelLightEngine.EMPTY.
    pub fn empty() -> Self {
        Self {
            level_height_accessor: LevelHeightAccessorImpl::create(0, 0),
            block_engine: None,
            sky_engine: None,
        }
    }

    pub fn block_engine(&self) -> Option<&BlockLightEngine> {
        self.block_engine.as_ref()
    }

    pub fn sky_engine(&self) -> Option<&SkyLightEngine> {
        self.sky_engine.as_ref()
    }

    pub fn get_layer_listener(&self, layer: LightLayer) -> &dyn LayerLightEventListener {
        match layer {
            LightLayer::Block => match &self.block_engine {
                Some(engine) => engine,
                None => &DummyLightLayerEventListener,
            },
            LightLayer::Sky => match &self.sky_engine {
                Some(engine) => engine,
                None => &DummyLightLayerEventListener,
            },
        }
    }

    pub fn get_debug_data(&self, layer: LightLayer, pos: SectionPos) -> &'static str {
        match layer {
            LightLayer::Block => match &self.block_engine {
                Some(engine) => engine.engine.get_debug_data(pos.as_long()),
                None => "n/a",
            },
            LightLayer::Sky => match &self.sky_engine {
                Some(engine) => engine.engine.get_debug_data(pos.as_long()),
                None => "n/a",
            },
        }
    }

    pub fn queue_section_data(
        &mut self,
        layer: LightLayer,
        pos: SectionPos,
        data: Option<DataLayer>,
    ) {
        match layer {
            LightLayer::Block => {
                if let Some(engine) = &mut self.block_engine {
                    engine.engine.queue_section_data(pos.as_long(), data);
                }
            }
            LightLayer::Sky => {
                if let Some(engine) = &mut self.sky_engine {
                    engine.engine.queue_section_data(pos.as_long(), data);
                }
            }
        }
    }

    pub fn retain_data(&mut self, pos: ChunkPos, retain: bool) {
        if let Some(engine) = &mut self.block_engine {
            engine.engine.retain_data(pos, retain);
        }
        if let Some(engine) = &mut self.sky_engine {
            engine.engine.retain_data(pos, retain);
        }
    }

    pub fn get_raw_brightness(&self, pos: BlockPos, sky_dampen: i32) -> i32 {
        let sky_light = match &self.sky_engine {
            None => 0,
            Some(engine) => engine.get_light_value(pos) - sky_dampen,
        };
        let block_light = match &self.block_engine {
            None => 0,
            Some(engine) => engine.get_light_value(pos),
        };
        block_light.max(sky_light)
    }

    pub fn light_on_in_column(&self, section_zero_node: i64) -> bool {
        match &self.block_engine {
            None => true,
            Some(block) => {
                block.engine.storage.light_on_in_column(section_zero_node)
                    && match &self.sky_engine {
                        None => true,
                        Some(sky) => sky.engine.storage.light_on_in_column(section_zero_node),
                    }
            }
        }
    }

    pub fn get_light_section_count(&self) -> i32 {
        self.level_height_accessor.get_sections_count() + 2
    }

    pub fn get_min_light_section(&self) -> i32 {
        self.level_height_accessor.get_min_section_y() - 1
    }

    pub fn get_max_light_section(&self) -> i32 {
        self.get_min_light_section() + self.get_light_section_count()
    }

    /// C4 integration: light every chunk in the square
    /// center +/- radius (radius 0 = single chunk; neighbours
    /// inside the square exchange border light, outside reads as
    /// missing chunk = bedrock state / empty sky sources, as OG).
    /// Returns total queue entries processed.
    pub fn light_area(
        &mut self,
        chunks: &mut LightChunks,
        center: ChunkPos,
        radius: i32,
        air_state: &BlockState,
    ) -> i32 {
        let mut positions = Vec::new();
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                positions.push(ChunkPos::new(center.x() + dx, center.z() + dz));
            }
        }
        for pos in &positions {
            if let Some(chunk) = chunks.chunks.get_mut(pos) {
                chunk.access_mut().fill_sky_light_sources(air_state);
            }
        }
        let min_section = self.get_min_light_section();
        let max_section = self.get_max_light_section() - 1;
        for pos in &positions {
            for section_y in min_section..=max_section {
                let section_empty = match chunks.chunks.get(pos) {
                    None => true,
                    Some(chunk) => {
                        let index = chunk.access().get_section_index_from_section_y(section_y);
                        if index < 0 || index as usize >= chunk.access().get_sections().len() {
                            true
                        } else {
                            chunk.access().get_section(index).has_only_air()
                        }
                    }
                };
                self.update_section_status(
                    SectionPos::of_chunk_pos(*pos, section_y),
                    section_empty,
                );
            }
        }
        for pos in &positions {
            self.set_light_enabled_with_source(*pos, true, chunks);
        }
        for pos in &positions {
            self.propagate_light_sources(*pos, chunks);
        }
        let mut total = 0;
        loop {
            total += self.run_light_updates(chunks);
            if !self.has_light_work() {
                break;
            }
        }
        total
    }

    /// G7 streaming load: light one newly inserted chunk
    /// against its already-lit neighbours.
    pub fn light_chunk(
        &mut self,
        chunks: &mut LightChunks,
        pos: ChunkPos,
        air_state: &BlockState,
    ) -> i32 {
        self.light_area(chunks, pos, 0, air_state)
    }

    /// G7 streaming unload. The caller removes the chunk
    /// from `chunks` first; this purges its light data and
    /// relights the border. Light-dirty sections are
    /// reported through chunks.light_dirty as usual.
    pub fn unload_chunk(&mut self, chunks: &mut LightChunks, pos: ChunkPos) -> i32 {
        let min_section = self.get_min_light_section();
        let max_section = self.get_max_light_section() - 1;
        for section_y in min_section..=max_section {
            self.update_section_status(SectionPos::of_chunk_pos(pos, section_y), true);
        }
        self.set_light_enabled(pos, false);
        self.retain_data(pos, false);
        let mut total = 0;
        loop {
            total += self.run_light_updates(chunks);
            if !self.has_light_work() {
                break;
            }
        }
        total
    }

    fn set_light_enabled_with_source(
        &mut self,
        pos: ChunkPos,
        enable: bool,
        chunk_source: &dyn LightChunkGetter,
    ) {
        if let Some(engine) = &mut self.block_engine {
            engine.set_light_enabled(pos, enable);
        }
        if let Some(engine) = &mut self.sky_engine {
            engine.set_light_enabled_with_source(pos, enable, chunk_source);
        }
    }

    /// C7 relight path: call after the block state at `pos` has
    /// been changed in `chunks` from old to new. Mirrors
    /// LevelChunk.setBlockState's light steps, then runs updates
    /// to quiescence. Returns queue entries processed.
    pub fn on_block_changed(
        &mut self,
        chunks: &mut LightChunks,
        pos: BlockPos,
        old_state: &BlockState,
        new_state: &BlockState,
        section_was_empty: bool,
        section_is_empty: bool,
    ) -> i32 {
        if section_was_empty != section_is_empty {
            self.update_section_status(SectionPos::of_block_pos(pos), section_is_empty);
        }
        if has_different_light_properties(old_state, new_state) {
            let chunk_pos = ChunkPos::containing(pos);
            if let Some(chunk) = chunks.chunks.get_mut(&chunk_pos) {
                chunk.update_sky_light_sources(pos);
            }
            self.check_block(pos);
        }
        let mut total = 0;
        loop {
            total += self.run_light_updates(chunks);
            if !self.has_light_work() {
                break;
            }
        }
        total
    }
}

impl LightEventListener for LevelLightEngine {
    fn check_block(&mut self, pos: BlockPos) {
        if let Some(engine) = &mut self.block_engine {
            engine.check_block(pos);
        }
        if let Some(engine) = &mut self.sky_engine {
            engine.check_block(pos);
        }
    }

    fn has_light_work(&self) -> bool {
        (match &self.sky_engine {
            Some(engine) => engine.has_light_work(),
            None => false,
        }) || (match &self.block_engine {
            Some(engine) => engine.has_light_work(),
            None => false,
        })
    }

    fn run_light_updates(&mut self, chunk_source: &dyn LightChunkGetter) -> i32 {
        let mut count = 0;
        if let Some(engine) = &mut self.block_engine {
            count += engine.run_light_updates(chunk_source);
        }
        if let Some(engine) = &mut self.sky_engine {
            count += engine.run_light_updates(chunk_source);
        }
        count
    }

    fn update_section_status(&mut self, pos: SectionPos, section_empty: bool) {
        if let Some(engine) = &mut self.block_engine {
            engine.update_section_status(pos, section_empty);
        }
        if let Some(engine) = &mut self.sky_engine {
            engine.update_section_status(pos, section_empty);
        }
    }

    fn set_light_enabled(&mut self, pos: ChunkPos, enable: bool) {
        if let Some(engine) = &mut self.block_engine {
            engine.set_light_enabled(pos, enable);
        }
        if let Some(engine) = &mut self.sky_engine {
            engine.set_light_enabled(pos, enable);
        }
    }

    fn propagate_light_sources(&mut self, pos: ChunkPos, chunk_source: &dyn LightChunkGetter) {
        if let Some(engine) = &mut self.block_engine {
            engine.propagate_light_sources(pos, chunk_source);
        }
        if let Some(engine) = &mut self.sky_engine {
            engine.propagate_light_sources(pos, chunk_source);
        }
    }
}
