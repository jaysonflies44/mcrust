//! Port of `net/minecraft/world/level/lighting/LightEventListener`
//! — C4, TESTED_PARTIAL. Decompiled + bytecode-checked 2026-12-30.
//! Adaptation: runLightUpdates takes the chunk source (engines do
//! not store it; borrow rules), checkBlock/updateSectionStatus/
//! setLightEnabled/propagateLightSources keep OG signatures.

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::world::level::chunk::light_chunk_getter::LightChunkGetter;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;

pub trait LightEventListener {
    fn check_block(&mut self, pos: BlockPos);
    fn has_light_work(&self) -> bool;
    fn run_light_updates(&mut self, chunk_source: &dyn LightChunkGetter) -> i32;
    fn update_section_status(&mut self, pos: SectionPos, section_empty: bool);
    fn set_light_enabled(&mut self, pos: ChunkPos, enable: bool);
    fn propagate_light_sources(&mut self, pos: ChunkPos, chunk_source: &dyn LightChunkGetter);

    fn update_section_status_at_block(&mut self, pos: BlockPos, section_empty: bool) {
        self.update_section_status(SectionPos::of_block_pos(pos), section_empty);
    }
}
