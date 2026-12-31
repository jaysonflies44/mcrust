//! Port of `net/minecraft/world/level/levelgen/Heightmap`
//! (+ nested `Types`, `Usage`) — C2, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30
//! (tools/evidence_c2.py). Types in OG order with usage + predicate:
//! WORLD_SURFACE_WG(0, WORLDGEN, not-air), WORLD_SURFACE(1, CLIENT,
//! not-air), OCEAN_FLOOR_WG(2, WORLDGEN, motion-tag), OCEAN_FLOOR(3,
//! LIVE_WORLD, motion-tag), MOTION_BLOCKING(4, CLIENT, motion-tag
//! or fluid), MOTION_BLOCKING_NO_LEAVES(5, CLIENT, no-leaves-tag or
//! fluid). Storage SimpleBitStorage(ceillog2(height+1), 256),
//! index x + z*16, stored = height - minY.
//! Rust adaptation: min_y/height stored instead of ChunkAccess ref;
//! prime/update take a state lookup closure (DECISIONS.md C2).
//! Deferred: serialization name codec, debug rendering.

use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::util::bit_storage::BitStorage;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::simple_bit_storage::SimpleBitStorage;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Usage {
    Worldgen,
    LiveWorld,
    Client,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Types {
    WorldSurfaceWg,
    WorldSurface,
    OceanFloorWg,
    OceanFloor,
    MotionBlocking,
    MotionBlockingNoLeaves,
}

impl Types {
    pub const VALUES: [Types; 6] = [
        Types::WorldSurfaceWg,
        Types::WorldSurface,
        Types::OceanFloorWg,
        Types::OceanFloor,
        Types::MotionBlocking,
        Types::MotionBlockingNoLeaves,
    ];

    pub fn get_id(&self) -> i32 {
        *self as i32
    }

    pub fn get_serialization_key(&self) -> &'static str {
        match self {
            Types::WorldSurfaceWg => "WORLD_SURFACE_WG",
            Types::WorldSurface => "WORLD_SURFACE",
            Types::OceanFloorWg => "OCEAN_FLOOR_WG",
            Types::OceanFloor => "OCEAN_FLOOR",
            Types::MotionBlocking => "MOTION_BLOCKING",
            Types::MotionBlockingNoLeaves => "MOTION_BLOCKING_NO_LEAVES",
        }
    }

    pub fn get_usage(&self) -> Usage {
        match self {
            Types::WorldSurfaceWg | Types::OceanFloorWg => Usage::Worldgen,
            Types::OceanFloor => Usage::LiveWorld,
            Types::WorldSurface | Types::MotionBlocking | Types::MotionBlockingNoLeaves => {
                Usage::Client
            }
        }
    }

    pub fn send_to_client(&self) -> bool {
        self.get_usage() == Usage::Client
    }

    pub fn keep_after_worldgen(&self) -> bool {
        self.get_usage() != Usage::Worldgen
    }

    pub fn is_opaque(&self, state: &BlockState) -> bool {
        match self {
            Types::WorldSurfaceWg | Types::WorldSurface => !state.is_air(),
            Types::OceanFloorWg | Types::OceanFloor => state.blocks_motion_in_heightmap(),
            Types::MotionBlocking => state.blocks_motion_in_heightmap() || !state.fluid_is_empty(),
            Types::MotionBlockingNoLeaves => {
                state.blocks_motion_in_heightmap_no_leaves() || !state.fluid_is_empty()
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Heightmap {
    min_y: i32,
    height: i32,
    data: SimpleBitStorage,
    heightmap_type: Types,
}

impl Heightmap {
    pub fn new(min_y: i32, height: i32, heightmap_type: Types) -> Self {
        let height_bits = mth::ceillog2(height + 1);
        Self {
            min_y,
            height,
            data: SimpleBitStorage::new(height_bits, 256),
            heightmap_type,
        }
    }

    fn get_index(x: i32, z: i32) -> i32 {
        x + z * 16
    }

    /// OG primeHeightmaps: per column, scan down from
    /// highestSectionPosition+16-1 to minY; skip Blocks.AIR states
    /// (is_air flag; cave/void air not in starter set); each
    /// heightmap is set by the first opaque state and removed from
    /// the remaining set; stop when none remain.
    pub fn prime_heightmaps(
        chunk_min_y: i32,
        highest_section_position: i32,
        state_at: &dyn Fn(i32, i32, i32) -> BlockState,
        heightmaps: &mut [&mut Heightmap],
    ) {
        if heightmaps.is_empty() {
            return;
        }
        let start_y = highest_section_position + SectionPos::SECTION_SIZE - 1;
        for x in 0..16 {
            for z in 0..16 {
                let mut remaining: Vec<usize> = (0..heightmaps.len()).collect();
                let mut y = start_y;
                while y >= chunk_min_y {
                    let state = state_at(x, y, z);
                    if !state.is_air() {
                        remaining.retain(|&i| {
                            if heightmaps[i].heightmap_type.is_opaque(&state) {
                                heightmaps[i].set_height(x, z, y + 1);
                                false
                            } else {
                                true
                            }
                        });
                        if remaining.is_empty() {
                            break;
                        }
                    }
                    y -= 1;
                }
            }
        }
    }

    pub fn update(
        &mut self,
        local_x: i32,
        local_y: i32,
        local_z: i32,
        state: &BlockState,
        state_at: &dyn Fn(i32, i32, i32) -> BlockState,
    ) -> bool {
        let first_available = self.get_first_available(local_x, local_z);
        if local_y <= first_available - 2 {
            return false;
        }
        if self.heightmap_type.is_opaque(state) {
            if local_y >= first_available {
                self.set_height(local_x, local_z, local_y + 1);
                return true;
            }
        } else if first_available - 1 == local_y {
            let mut y = local_y - 1;
            while y >= self.min_y {
                let below = state_at(local_x, y, local_z);
                if self.heightmap_type.is_opaque(&below) {
                    self.set_height(local_x, local_z, y + 1);
                    return true;
                }
                y -= 1;
            }
            self.set_height(local_x, local_z, self.min_y);
            return true;
        }
        false
    }

    pub fn get_first_available(&self, x: i32, z: i32) -> i32 {
        self.data.get(Self::get_index(x, z)) + self.min_y
    }

    pub fn get_highest_taken(&self, x: i32, z: i32) -> i32 {
        self.get_first_available(x, z) - 1
    }

    fn set_height(&mut self, x: i32, z: i32, height: i32) {
        self.data.set(Self::get_index(x, z), height - self.min_y);
    }

    /// Returns false (OG warns + reprimes) when lengths mismatch.
    pub fn set_raw_data(&mut self, data: &[i64]) -> bool {
        if self.data.get_raw().len() != data.len() {
            return false;
        }
        self.data.get_raw_mut().copy_from_slice(data);
        true
    }

    pub fn get_raw_data(&self) -> &[i64] {
        self.data.get_raw()
    }

    pub fn heightmap_type(&self) -> Types {
        self.heightmap_type
    }

    pub fn min_y(&self) -> i32 {
        self.min_y
    }

    pub fn height(&self) -> i32 {
        self.height
    }
}
