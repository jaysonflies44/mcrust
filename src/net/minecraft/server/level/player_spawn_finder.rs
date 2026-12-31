//! Port of `net/minecraft/server/level/PlayerSpawnFinder` — C3b
//! subset, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.
//!
//! Ported: getSpawnPosInChunk + getLevelRespawnPos for a generated
//! terrain chunk. Adaptations (fluids omitted from placed chunks,
//! starter blocks are full cubes): the OG underwater rejection
//! (WORLD_SURFACE vs OCEAN_FLOOR) and fluid scan break are decided
//! from the generation report's fluid tops — a column with fluid
//! above its top solid is rejected, equivalent for terrain
//! columns; full upward collision face is "placed block is not
//! air" for starter terrain blocks. Deferred: async candidate
//! finder, respawn radius, collision/no-liquid bounding box, world
//! border, game rules, spectator/adventure paths, cave-world
//! spawn height.

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::world::level::chunk::level_chunk::LevelChunk;
use crate::net::minecraft::world::level::levelgen::heightmap::Types;

pub fn get_spawn_pos_in_chunk(
    chunk: &mut LevelChunk,
    fluid_top: &[Option<i32>],
) -> Option<BlockPos> {
    let chunk_pos = chunk.get_pos();
    for x in chunk_pos.get_min_block_x()..=chunk_pos.get_max_block_x() {
        for z in chunk_pos.get_min_block_z()..=chunk_pos.get_max_block_z() {
            if let Some(valid) = get_level_respawn_pos(chunk, fluid_top, x, z) {
                return Some(valid);
            }
        }
    }
    None
}

pub fn get_level_respawn_pos(
    chunk: &mut LevelChunk,
    fluid_top: &[Option<i32>],
    x: i32,
    z: i32,
) -> Option<BlockPos> {
    let min_y = chunk.access().get_min_y();
    let top_y = chunk.get_height(Types::MotionBlocking, x & 15, z & 15);
    if top_y < min_y {
        return None;
    }
    // OG: surface <= topY && surface > oceanFloor rejects
    // underwater columns; with fluids omitted that is exactly
    // "fluid exists above the top solid block".
    let column_index = ((x & 15) + (z & 15) * 16) as usize;
    if let Some(fluid_y) = fluid_top.get(column_index).copied().flatten() {
        if fluid_y > top_y {
            return None;
        }
    }
    for y in (min_y..=top_y + 1).rev() {
        let block_state = chunk.get_block_state_xyz(x, y, z);
        if !block_state.is_air() {
            return Some(BlockPos::new(x, y + 1, z));
        }
    }
    None
}
