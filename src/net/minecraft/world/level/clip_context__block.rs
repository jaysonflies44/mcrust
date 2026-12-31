//! Port of `net/minecraft/world/level/ClipContext$Block` — C7,
//! TESTED_PARTIAL (evidence_c7.py): COLLIDER -> collision
//! shape, OUTLINE -> shape, VISUAL -> visual shape.
//! H fix: LiquidBlock.getShape returns Shapes.empty()
//! (decompiled 2026-12-31), so water/lava are never the
//! crosshair outline target; fluid picking is the
//! separate ClipContext$Fluid shape (bucket context).
//! I2 fix: starter vegetation shapes are the exact OG
//! getShape boxes (TallGrassBlock column(12,0,13),
//! BushBlock column(16,0,13), MushroomBlock
//! column(6,0,6), SaplingBlock column(12,0,12),
//! LeafLitterBlock SegmentableBlock union), resolved
//! into BlockState outline boxes in Block::resolve_flags
//! — the outline/raycast no longer treats short grass
//! as a full cube floating in air. General shape system
//! still deferred (Phase 5/10 remainder); collision for
//! plants is empty in OG (noCollision) but the starter
//! collision path does not consume this getter.

use super::block_getter::BlockGetter;
use super::clip_context__shape_getter::ShapeGetter;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::phys::aabb::Aabb;
use crate::net::minecraft::world::phys::shapes::voxel_shape::VoxelShape;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipContextBlock {
    Collider,
    Outline,
    Visual,
}

impl ShapeGetter for ClipContextBlock {
    fn get(&self, state: &BlockState, _level: &dyn BlockGetter, _pos: BlockPos) -> VoxelShape {
        VoxelShape {
            boxes: state
                .outline_boxes()
                .iter()
                .map(|b| {
                    Aabb::new(
                        b[0] as f64 / 16.0,
                        b[1] as f64 / 16.0,
                        b[2] as f64 / 16.0,
                        b[3] as f64 / 16.0,
                        b[4] as f64 / 16.0,
                        b[5] as f64 / 16.0,
                    )
                })
                .collect(),
        }
    }
}
