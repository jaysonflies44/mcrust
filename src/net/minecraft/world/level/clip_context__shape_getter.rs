//! Port of `net/minecraft/world/level/ClipContext$ShapeGetter`
//! — C7, TESTED_PARTIAL (evidence_c7.py). Functional interface
//! represented by the ClipContextBlock::get method.

use super::block_getter::BlockGetter;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::phys::shapes::voxel_shape::VoxelShape;

pub trait ShapeGetter {
    fn get(&self, state: &BlockState, level: &dyn BlockGetter, pos: BlockPos) -> VoxelShape;
}
