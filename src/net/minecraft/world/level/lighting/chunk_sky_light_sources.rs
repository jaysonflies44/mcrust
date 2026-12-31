//! Port of `net/minecraft/world/level/lighting/ChunkSkyLightSources`
//! — C4, TESTED_PARTIAL.
//!
//! Decompiled individually + bytecode-checked 2026-12-30. Per
//! column (x + z*16) the lowest Y that is a sky-light source,
//! stored in SimpleBitStorage(ceillog2(maxY-minY+1), 256) offset
//! by minY = levelMinY-1 (maxY = levelMaxY+1); the stored value
//! minY reads back as NEGATIVE_INFINITY (sources extend below the
//! world). fillFrom scans each column top-down for the first
//! occluded edge (bottom state lightDampening != 0, or face shapes
//! occlude — starter shapes are empty for light, so dampening
//! decides; general shapes deferred with VoxelShape). update()
//! rechecks the two edges around a changed block.
//!
//! Adaptation: OG update(BlockGetter, x, y, z) reads states via
//! the level at (localX, y, localZ); here a state_at closure with
//! the same coordinates. MutableBlockPos cursors are locals.

use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::util::bit_storage::BitStorage;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::simple_bit_storage::SimpleBitStorage;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::chunk::chunk_access::ChunkAccess;
use crate::net::minecraft::world::level::level_height_accessor::{
    LevelHeightAccessor, LevelHeightAccessorImpl,
};

const SIZE: i32 = 16;
pub const NEGATIVE_INFINITY: i32 = i32::MIN;

#[derive(Clone, Debug)]
pub struct ChunkSkyLightSources {
    min_y: i32,
    heightmap: SimpleBitStorage,
}

impl ChunkSkyLightSources {
    pub fn new(level: LevelHeightAccessorImpl) -> Self {
        let min_y = level.get_min_y() - 1;
        let max_y = level.get_max_y() + 1;
        let bits = mth::ceillog2(max_y - min_y + 1);
        Self {
            min_y,
            heightmap: SimpleBitStorage::new(bits, 256),
        }
    }

    pub fn fill_from(&mut self, chunk: &ChunkAccess, air: &BlockState) {
        let max_section_index = chunk.get_highest_filled_section_index();
        if max_section_index == -1 {
            self.fill(self.min_y);
        } else {
            for z in 0..16 {
                for x in 0..16 {
                    let initial_edge_y = self
                        .find_lowest_source_y(chunk, max_section_index, x, z, air)
                        .max(self.min_y);
                    self.set(index(x, z), initial_edge_y);
                }
            }
        }
    }

    fn find_lowest_source_y(
        &self,
        chunk: &ChunkAccess,
        top_section_index: i32,
        x: i32,
        z: i32,
        air: &BlockState,
    ) -> i32 {
        let top_y = SectionPos::section_to_block_coord(
            chunk.get_section_y_from_section_index(top_section_index) + 1,
        );
        let mut top_pos_y = top_y;
        let mut bottom_pos_y = top_y - 1;
        let mut top_state = air.clone();
        for section_index in (0..=top_section_index).rev() {
            let section = chunk.get_section(section_index);
            if section.has_only_air() {
                top_state = air.clone();
                let section_y = chunk.get_section_y_from_section_index(section_index);
                top_pos_y = SectionPos::section_to_block_coord(section_y);
                bottom_pos_y = top_pos_y - 1;
            } else {
                for y in (0..16).rev() {
                    let bottom_state = section.get_block_state(x, y, z);
                    if is_edge_occluded(&top_state, &bottom_state) {
                        return top_pos_y;
                    }
                    top_state = bottom_state;
                    top_pos_y = bottom_pos_y;
                    bottom_pos_y -= 1;
                }
            }
        }
        self.min_y
    }

    /// OG update(level, x, y, z): x/z are chunk-local, y world.
    pub fn update(
        &mut self,
        state_at: &dyn Fn(i32, i32, i32) -> BlockState,
        x: i32,
        y: i32,
        z: i32,
    ) -> bool {
        let upper_edge_y = y + 1;
        let index = index(x, z);
        let current_lowest_source_y = self.get(index);
        if upper_edge_y < current_lowest_source_y {
            return false;
        }
        let top_state = state_at(x, y + 1, z);
        let middle_state = state_at(x, y, z);
        if self.update_edge(
            state_at,
            index,
            current_lowest_source_y,
            x,
            y + 1,
            z,
            &top_state,
            &middle_state,
        ) {
            return true;
        }
        let bottom_state = state_at(x, y - 1, z);
        self.update_edge(
            state_at,
            index,
            current_lowest_source_y,
            x,
            y,
            z,
            &middle_state,
            &bottom_state,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn update_edge(
        &mut self,
        state_at: &dyn Fn(i32, i32, i32) -> BlockState,
        index: i32,
        old_top_edge_y: i32,
        x: i32,
        top_y: i32,
        z: i32,
        top_state: &BlockState,
        bottom_state: &BlockState,
    ) -> bool {
        let checked_edge_y = top_y;
        if is_edge_occluded(top_state, bottom_state) {
            if checked_edge_y > old_top_edge_y {
                self.set(index, checked_edge_y);
                return true;
            }
        } else if checked_edge_y == old_top_edge_y {
            let lowest = self.find_lowest_source_below(state_at, x, top_y - 1, z, bottom_state);
            self.set(index, lowest);
            return true;
        }
        false
    }

    fn find_lowest_source_below(
        &self,
        state_at: &dyn Fn(i32, i32, i32) -> BlockState,
        x: i32,
        start_y: i32,
        z: i32,
        start_state: &BlockState,
    ) -> i32 {
        let mut top_pos_y = start_y;
        let mut bottom_pos_y = start_y - 1;
        let mut top_state = start_state.clone();
        while bottom_pos_y >= self.min_y {
            let bottom_state = state_at(x, bottom_pos_y, z);
            if is_edge_occluded(&top_state, &bottom_state) {
                return top_pos_y;
            }
            top_state = bottom_state;
            top_pos_y = bottom_pos_y;
            bottom_pos_y -= 1;
        }
        self.min_y
    }

    pub fn get_lowest_source_y(&self, x: i32, z: i32) -> i32 {
        let value = self.get(index(x, z));
        self.extend_sources_below_world(value)
    }

    pub fn get_highest_lowest_source_y(&self) -> i32 {
        let mut max_value = i32::MIN;
        for i in 0..self.heightmap.get_size() {
            let value = self.heightmap.get(i);
            if value > max_value {
                max_value = value;
            }
        }
        self.extend_sources_below_world(max_value + self.min_y)
    }

    fn fill(&mut self, lowest_source_y: i32) {
        let value = lowest_source_y - self.min_y;
        for i in 0..self.heightmap.get_size() {
            self.heightmap.set(i, value);
        }
    }

    fn set(&mut self, index: i32, value: i32) {
        self.heightmap.set(index, value - self.min_y);
    }

    fn get(&self, index: i32) -> i32 {
        self.heightmap.get(index) + self.min_y
    }

    fn extend_sources_below_world(&self, value: i32) -> i32 {
        if value == self.min_y {
            NEGATIVE_INFINITY
        } else {
            value
        }
    }
}

fn index(x: i32, z: i32) -> i32 {
    x + z * SIZE
}

fn is_edge_occluded(top_state: &BlockState, bottom_state: &BlockState) -> bool {
    if bottom_state.get_light_dampening() != 0 {
        return true;
    }
    // Shapes.faceShapeOccludes(getOcclusionShape(top, DOWN),
    // getOcclusionShape(bottom, UP)): empty unless canOcclude &&
    // useShapeForLightOcclusion; starter set never uses shapes.
    let top_shape_full = top_state.can_occlude() && top_state.use_shape_for_light_occlusion();
    let bottom_shape_full =
        bottom_state.can_occlude() && bottom_state.use_shape_for_light_occlusion();
    top_shape_full && bottom_shape_full
}
