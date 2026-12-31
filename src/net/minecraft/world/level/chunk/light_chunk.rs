//! Port of `net/minecraft/world/level/chunk/LightChunk` — C4,
//! TESTED_PARTIAL. Decompiled + bytecode-checked 2026-12-30:
//! findBlockLightSources(consumer) + getSkyLightSources() over
//! BlockGetter. Implemented by LevelChunk (ChunkAccess holds the
//! sources; findBlockLightSources scans sections, OG
//! ChunkAccess.findBlocks).

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::lighting::chunk_sky_light_sources::ChunkSkyLightSources;

pub trait LightChunk {
    fn find_block_light_sources(&self, consumer: &mut dyn FnMut(BlockPos, &BlockState));
    fn get_sky_light_sources(&self) -> &ChunkSkyLightSources;
}
