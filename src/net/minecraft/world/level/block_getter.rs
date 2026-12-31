//! Port of `net/minecraft/world/level/BlockGetter` — C7,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c7.py). Ported: clip,
//! clipWithInteractionOverride (interaction shape empty for
//! starters, so override never fires — structure kept),
//! traverseBlocks exact DDA. Deferred: isBlockInLine,
//! forEachBlockIntersectedBetween family, getBlockFloorHeight,
//! block entities.

use super::clip_context::ClipContext;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::phys::block_hit_result::BlockHitResult;
use crate::net::minecraft::world::phys::shapes::voxel_shape::VoxelShape;
use crate::net::minecraft::world::phys::vec3::Vec3;

pub trait BlockGetter {
    fn get_block_state(&self, pos: BlockPos) -> BlockState;

    /// OG BlockGetter.clip(ClipContext).
    fn clip(&self, context: &ClipContext) -> BlockHitResult
    where
        Self: Sized,
    {
        traverse_blocks(context.get_from(), context.get_to(), &mut |pos| {
            let state = self.get_block_state(pos);
            let from = context.get_from();
            let to = context.get_to();
            let block_shape = context.get_block_shape(&state, self, pos);
            let block_result = self.clip_with_interaction_override(from, to, pos, &block_shape);
            let fluid_shape = context.get_fluid_shape(&state, self, pos);
            let liquid_result = fluid_shape.clip(from, to, pos);
            let block_dist = block_result
                .map(|r| from.distance_to_sqr(r.get_location()))
                .unwrap_or(f64::MAX);
            let liquid_dist = liquid_result
                .map(|r| from.distance_to_sqr(r.get_location()))
                .unwrap_or(f64::MAX);
            if block_dist <= liquid_dist {
                block_result
            } else {
                liquid_result
            }
        })
    }

    /// OG clipWithInteractionOverride: interaction shape is
    /// Shapes.empty() for every starter block, so the override
    /// hit is always None and the outline result stands.
    fn clip_with_interaction_override(
        &self,
        from: Vec3,
        to: Vec3,
        pos: BlockPos,
        block_shape: &VoxelShape,
    ) -> Option<BlockHitResult> {
        block_shape.clip(from, to, pos)
    }
}

/// OG BlockGetter.traverseBlocks: exact DDA with -1e-7 endpoint
/// extrapolation and Z>Y>X tie-breaking (evidence_c7.py).
pub fn traverse_blocks(
    from: Vec3,
    to: Vec3,
    consumer: &mut dyn FnMut(BlockPos) -> Option<BlockHitResult>,
) -> BlockHitResult {
    let miss = |from: Vec3, to: Vec3| {
        let delta = from.subtract(to);
        BlockHitResult::miss(
            to,
            Direction::get_approximate_nearest_f64(delta.x, delta.y, delta.z),
            BlockPos::containing(to.x, to.y, to.z),
        )
    };
    if from == to {
        return miss(from, to);
    }
    let to_x = mth::lerp_f64(-1.0e-7, to.x, from.x);
    let to_y = mth::lerp_f64(-1.0e-7, to.y, from.y);
    let to_z = mth::lerp_f64(-1.0e-7, to.z, from.z);
    let from_x = mth::lerp_f64(-1.0e-7, from.x, to.x);
    let from_y = mth::lerp_f64(-1.0e-7, from.y, to.y);
    let from_z = mth::lerp_f64(-1.0e-7, from.z, to.z);
    let mut cx = mth::floor_f64(from_x);
    let mut cy = mth::floor_f64(from_y);
    let mut cz = mth::floor_f64(from_z);
    if let Some(first) = consumer(BlockPos::new(cx, cy, cz)) {
        return first;
    }
    let dx = to_x - from_x;
    let dy = to_y - from_y;
    let dz = to_z - from_z;
    let sign_x = mth::sign(dx);
    let sign_y = mth::sign(dy);
    let sign_z = mth::sign(dz);
    let t_delta_x = if sign_x == 0 {
        f64::MAX
    } else {
        sign_x as f64 / dx
    };
    let t_delta_y = if sign_y == 0 {
        f64::MAX
    } else {
        sign_y as f64 / dy
    };
    let t_delta_z = if sign_z == 0 {
        f64::MAX
    } else {
        sign_z as f64 / dz
    };
    let mut tx = t_delta_x
        * if sign_x > 0 {
            1.0 - mth::frac_f64(from_x)
        } else {
            mth::frac_f64(from_x)
        };
    let mut ty = t_delta_y
        * if sign_y > 0 {
            1.0 - mth::frac_f64(from_y)
        } else {
            mth::frac_f64(from_y)
        };
    let mut tz = t_delta_z
        * if sign_z > 0 {
            1.0 - mth::frac_f64(from_z)
        } else {
            mth::frac_f64(from_z)
        };
    while tx <= 1.0 || ty <= 1.0 || tz <= 1.0 {
        if tx < ty {
            if tx < tz {
                cx += sign_x;
                tx += t_delta_x;
            } else {
                cz += sign_z;
                tz += t_delta_z;
            }
        } else if ty < tz {
            cy += sign_y;
            ty += t_delta_y;
        } else {
            cz += sign_z;
            tz += t_delta_z;
        }
        if let Some(result) = consumer(BlockPos::new(cx, cy, cz)) {
            return result;
        }
    }
    miss(from, to)
}
