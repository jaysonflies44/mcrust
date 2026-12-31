//! Port of `net/minecraft/world/level/ClipContext` — C7,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c7.py). CollisionContext field
//! deferred (starter shapes are context-independent).

use super::block_getter::BlockGetter;
use super::clip_context__block::ClipContextBlock;
use super::clip_context__fluid::ClipContextFluid;
use super::clip_context__shape_getter::ShapeGetter;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::material::fluid::Fluid;
use crate::net::minecraft::world::phys::aabb::Aabb;
use crate::net::minecraft::world::phys::shapes::voxel_shape::VoxelShape;
use crate::net::minecraft::world::phys::vec3::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct ClipContext {
    from: Vec3,
    to: Vec3,
    block: ClipContextBlock,
    fluid: ClipContextFluid,
}

impl ClipContext {
    pub fn new(from: Vec3, to: Vec3, block: ClipContextBlock, fluid: ClipContextFluid) -> Self {
        Self {
            from,
            to,
            block,
            fluid,
        }
    }
    pub fn get_to(&self) -> Vec3 {
        self.to
    }
    pub fn get_from(&self) -> Vec3 {
        self.from
    }
    pub fn get_block_shape(
        &self,
        state: &BlockState,
        level: &dyn BlockGetter,
        pos: BlockPos,
    ) -> VoxelShape {
        self.block.get(state, level, pos)
    }
    /// OG getFluidShape (G9): canPick(fluidState) ? the
    /// fluid shape (full footprint, height = getHeight) :
    /// empty. Bucket empty picks SOURCE_ONLY.
    pub fn get_fluid_shape(
        &self,
        state: &BlockState,
        level: &dyn BlockGetter,
        pos: BlockPos,
    ) -> VoxelShape {
        let fluid_state = state.get_fluid_state();
        if !self.fluid.can_pick(
            fluid_state.is_empty(),
            fluid_state.is_source(),
            fluid_state.is(Fluid::Water),
        ) {
            return VoxelShape::empty();
        }
        let above = level.get_block_state(pos.above()).get_fluid_state();
        let height = fluid_state.get_height(above) as f64;
        VoxelShape::create(Aabb::new(0.0, 0.0, 0.0, 1.0, height, 1.0))
    }
}
