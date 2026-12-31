//! Partial port of `net/minecraft/world/phys/shapes/Shapes` —
//! C6, TESTED_PARTIAL. Decompiled individually 2026-12-30.
//! Subset: block()/empty()/create(AABB) + collide(axis, moving,
//! shapes, distance) exactly as OG (early-out below 1e-7).
//! Join/occlusion/merger internals deferred.

use super::voxel_shape::VoxelShape;
use crate::net::minecraft::world::phys::aabb::Aabb;

pub fn block() -> VoxelShape {
    VoxelShape::block()
}
pub fn empty() -> VoxelShape {
    VoxelShape::empty()
}
pub fn create(aabb: Aabb) -> VoxelShape {
    VoxelShape::create(aabb)
}

/// OG Shapes.collide.
pub fn collide(axis: usize, moving: Aabb, shapes: &[VoxelShape], mut distance: f64) -> f64 {
    for shape in shapes {
        if distance.abs() < 1.0e-7 {
            return 0.0;
        }
        distance = shape.collide(axis, moving, distance);
    }
    distance
}
