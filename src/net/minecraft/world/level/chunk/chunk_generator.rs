//! Port of `net/minecraft/world/level/chunk/ChunkGenerator` — C3b
//! subset, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.
//!
//! Only the members the C3b terrain/spawn path needs: getOrigin
//! default, getSpawnHeight, getFirstFreeHeight /
//! getFirstOccupiedHeight over a NoiseColumn. Everything else
//! (biome source, structures, features, carvers, decoration,
//! mobs, codec) deferred.

use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::levelgen::heightmap::Types;
use crate::net::minecraft::world::level::levelgen::noise_column::NoiseColumn;

pub fn get_origin() -> ChunkPos {
    ChunkPos::ZERO
}

pub fn get_spawn_height() -> i32 {
    64
}

pub fn get_first_free_height(base_column: &NoiseColumn, heightmap_type: Types) -> i32 {
    match heightmap_type {
        Types::WorldSurfaceWg | Types::WorldSurface => base_column.top_block_y() + 1,
        _ => base_column.find_top_solid_block_y() + 1,
    }
}

pub fn get_first_occupied_height(base_column: &NoiseColumn, heightmap_type: Types) -> i32 {
    get_first_free_height(base_column, heightmap_type) - 1
}
