//! Port of `net/minecraft/world/level/lighting/LayerLightEventListener`
//! (+ DummyLightLayerEventListener) — C4, TESTED_PARTIAL.
//! Decompiled + bytecode-checked 2026-12-30. Dummy: no data, light
//! value 0, no work, all updates no-ops.

use super::light_event_listener::LightEventListener;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::world::level::chunk::data_layer::DataLayer;
use crate::net::minecraft::world::level::chunk::light_chunk_getter::LightChunkGetter;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;

pub trait LayerLightEventListener: LightEventListener {
    fn get_data_layer_data(&self, pos: SectionPos) -> Option<DataLayer>;
    fn get_light_value(&self, pos: BlockPos) -> i32;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DummyLightLayerEventListener;

impl LightEventListener for DummyLightLayerEventListener {
    fn check_block(&mut self, _pos: BlockPos) {}
    fn has_light_work(&self) -> bool {
        false
    }
    fn run_light_updates(&mut self, _chunk_source: &dyn LightChunkGetter) -> i32 {
        0
    }
    fn update_section_status(&mut self, _pos: SectionPos, _section_empty: bool) {}
    fn set_light_enabled(&mut self, _pos: ChunkPos, _enable: bool) {}
    fn propagate_light_sources(&mut self, _pos: ChunkPos, _chunk_source: &dyn LightChunkGetter) {}
}

impl LayerLightEventListener for DummyLightLayerEventListener {
    fn get_data_layer_data(&self, _pos: SectionPos) -> Option<DataLayer> {
        None
    }
    fn get_light_value(&self, _pos: BlockPos) -> i32 {
        0
    }
}
