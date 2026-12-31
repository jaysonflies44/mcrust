//! Port of `net/minecraft/world/level/chunk/LevelChunk` — C2,
//! TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30.
//! Constructor creates ChunkStatus.FULL.heightmapsAfter()
//! heightmaps unprimed: OCEAN_FLOOR, WORLD_SURFACE,
//! MOTION_BLOCKING, MOTION_BLOCKING_NO_LEAVES (verified in
//! ChunkStatus.java). getBlockState: in-range section with
//! !hasOnlyAir -> section state at (x&15,y&15,z&15), else air
//! default (also out of height). setBlockState(pos,state,flags):
//! section by index (out of range panics, OG throws); wasEmpty &&
//! state.isAir -> None; old==state -> None; updates MOTION_BLOCKING,
//! MOTION_BLOCKING_NO_LEAVES, OCEAN_FLOOR, WORLD_SURFACE heightmaps
//! in that order; markUnsaved; returns old.
//! Deferred (later tasks): light engine section status + sky light
//! sources, block entity removal/creation, neighbor updates
//! (affectNeighborsAfterRemoval), onPlace, ticks, entities,
//! postLoad, unsaved listener. Level not ported: constructor takes
//! ChunkPos + height accessor + container factory (the values OG
//! pulls from Level), documented in DECISIONS.md C2.

use super::chunk_access::ChunkAccess;
use super::light_chunk::LightChunk;
use super::paletted_container_factory::PalettedContainerFactory;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::level_height_accessor::{
    LevelHeightAccessor, LevelHeightAccessorImpl,
};
use crate::net::minecraft::world::level::levelgen::heightmap::{Heightmap, Types};
use crate::net::minecraft::world::level::lighting::chunk_sky_light_sources::ChunkSkyLightSources;

pub const FINAL_HEIGHTMAPS: [Types; 4] = [
    Types::OceanFloor,
    Types::WorldSurface,
    Types::MotionBlocking,
    Types::MotionBlockingNoLeaves,
];

#[derive(Clone)]
pub struct LevelChunk {
    access: ChunkAccess,
    default_block_state: BlockState,
}

impl LevelChunk {
    pub fn new(
        pos: ChunkPos,
        height_accessor: LevelHeightAccessorImpl,
        container_factory: &PalettedContainerFactory,
    ) -> Self {
        let mut access = ChunkAccess::new(pos, height_accessor, container_factory, 0, None);
        for heightmap_type in FINAL_HEIGHTMAPS {
            access.get_or_create_heightmap_unprimed(heightmap_type);
        }
        Self {
            access,
            default_block_state: container_factory.default_block_state().clone(),
        }
    }

    pub fn access(&self) -> &ChunkAccess {
        &self.access
    }

    pub fn access_mut(&mut self) -> &mut ChunkAccess {
        &mut self.access
    }

    pub fn get_pos(&self) -> ChunkPos {
        self.access.get_pos()
    }

    pub fn get_block_state(&self, pos: BlockPos) -> BlockState {
        self.get_block_state_xyz(pos.get_x(), pos.get_y(), pos.get_z())
    }

    pub fn get_block_state_xyz(&self, x: i32, y: i32, z: i32) -> BlockState {
        let section_index = self.access.get_section_index(y);
        if section_index >= 0 && (section_index as usize) < self.access.get_sections().len() {
            let section = self.access.get_section(section_index);
            if !section.has_only_air() {
                return section.get_block_state(x & 15, y & 15, z & 15);
            }
        }
        self.default_block_state.clone()
    }

    /// getFluidState emptiness (FluidState type deferred Phase 9).
    pub fn fluid_is_empty_xyz(&self, x: i32, y: i32, z: i32) -> bool {
        let section_index = self.access.get_section_index(y);
        if section_index >= 0 && (section_index as usize) < self.access.get_sections().len() {
            let section = self.access.get_section(section_index);
            if !section.has_only_air() {
                return section.fluid_is_empty(x & 15, y & 15, z & 15);
            }
        }
        true
    }

    pub fn set_block_state(
        &mut self,
        pos: BlockPos,
        state: BlockState,
        _flags: i32,
    ) -> Option<BlockState> {
        let y = pos.get_y();
        let section_index = self.access.get_section_index(y);
        let was_empty = self.access.get_section(section_index).has_only_air();
        if was_empty && state.is_air() {
            return None;
        }
        let local_x = pos.get_x() & 15;
        let local_y = y & 15;
        let local_z = pos.get_z() & 15;
        let old_state = self
            .access
            .get_section_mut(section_index)
            .set_block_state_default(local_x, local_y, local_z, state.clone());
        if old_state == state {
            return None;
        }
        for heightmap_type in [
            Types::MotionBlocking,
            Types::MotionBlockingNoLeaves,
            Types::OceanFloor,
            Types::WorldSurface,
        ] {
            self.update_heightmap(heightmap_type, local_x, y, local_z, &state);
        }
        self.access.mark_unsaved();
        Some(old_state)
    }

    fn update_heightmap(
        &mut self,
        heightmap_type: Types,
        local_x: i32,
        y: i32,
        local_z: i32,
        state: &BlockState,
    ) {
        if let Some(mut heightmap) = self.access.take_heightmap(heightmap_type) {
            let sections = self.access.get_sections();
            let min_y = self.access.get_min_y();
            let accessor = self.access.height_accessor();
            let air = self.default_block_state.clone();
            let state_at = |x: i32, yy: i32, z: i32| -> BlockState {
                let idx = accessor.get_section_index(yy);
                if idx >= 0 && (idx as usize) < sections.len() {
                    let section = &sections[idx as usize];
                    if !section.has_only_air() {
                        return section.get_block_state(x & 15, yy & 15, z & 15);
                    }
                }
                let _ = min_y;
                air.clone()
            };
            heightmap.update(local_x, y, local_z, state, &state_at);
            self.access.put_heightmap(heightmap);
        }
    }

    pub fn get_heightmap(&mut self, heightmap_type: Types) -> &Heightmap {
        if !self.access.has_primed_heightmap(heightmap_type) {
            self.prime_heightmaps(&[heightmap_type]);
        }
        self.access
            .heightmap_ref(heightmap_type)
            .expect("heightmap primed")
    }

    pub fn prime_heightmaps(&mut self, types: &[Types]) {
        let mut taken: Vec<Heightmap> = Vec::new();
        for &t in types {
            match self.access.take_heightmap(t) {
                Some(h) => taken.push(h),
                None => taken.push(Heightmap::new(
                    self.access.get_min_y(),
                    self.access.get_height(),
                    t,
                )),
            }
        }
        let highest = self.access.get_highest_section_position();
        let min_y = self.access.get_min_y();
        let sections = self.access.get_sections();
        let accessor = self.access.height_accessor();
        let air = self.default_block_state.clone();
        let state_at = |x: i32, y: i32, z: i32| -> BlockState {
            let idx = accessor.get_section_index(y);
            if idx >= 0 && (idx as usize) < sections.len() {
                let section = &sections[idx as usize];
                if !section.has_only_air() {
                    return section.get_block_state(x & 15, y & 15, z & 15);
                }
            }
            air.clone()
        };
        let mut refs: Vec<&mut Heightmap> = taken.iter_mut().collect();
        Heightmap::prime_heightmaps(min_y, highest, &state_at, &mut refs);
        for h in taken {
            self.access.put_heightmap(h);
        }
    }

    pub fn get_height(&mut self, heightmap_type: Types, x: i32, z: i32) -> i32 {
        self.get_heightmap(heightmap_type)
            .get_first_available(x & 15, z & 15)
            - 1
    }

    pub fn set_heightmap(&mut self, heightmap_type: Types, data: &[i64]) {
        let ok = {
            let heightmap = self.access.get_or_create_heightmap_unprimed(heightmap_type);
            heightmap.set_raw_data(data)
        };
        if !ok {
            self.prime_heightmaps(&[heightmap_type]);
        }
    }

    pub fn copy_heightmap(&mut self, from_type: Types, to_type: Types) {
        let data = self
            .access
            .get_or_create_heightmap_unprimed(from_type)
            .get_raw_data()
            .to_vec();
        self.set_heightmap(to_type, &data);
    }
}

impl LevelChunk {
    pub fn default_block_state(&self) -> &BlockState {
        &self.default_block_state
    }

    /// C4: LevelChunk.setBlockState's skyLightSources.update(this,
    /// localX, y, localZ) step, split out because the light engine
    /// checkBlock half lives in LevelLightEngine (no Level here).
    pub fn update_sky_light_sources(&mut self, pos: BlockPos) -> bool {
        let local_x = pos.get_x() & 15;
        let local_z = pos.get_z() & 15;
        let y = pos.get_y();
        let mut sources = self.access.get_sky_light_sources().clone();
        let chunk_pos = self.get_pos();
        let updated = {
            let access = &self.access;
            let air = self.default_block_state.clone();
            let state_at = |x: i32, yy: i32, z: i32| -> BlockState {
                let idx = access.get_section_index(yy);
                if idx >= 0 && (idx as usize) < access.get_sections().len() {
                    let section = access.get_section(idx);
                    if !section.has_only_air() {
                        return section.get_block_state(x & 15, yy & 15, z & 15);
                    }
                }
                let _ = chunk_pos;
                air.clone()
            };
            sources.update(&state_at, local_x, y, local_z)
        };
        *self.access.get_sky_light_sources_mut() = sources;
        updated
    }
}

impl LightChunk for LevelChunk {
    fn find_block_light_sources(&self, consumer: &mut dyn FnMut(BlockPos, &BlockState)) {
        self.access.find_block_light_sources(consumer);
    }

    fn get_sky_light_sources(&self) -> &ChunkSkyLightSources {
        self.access.get_sky_light_sources()
    }
}
