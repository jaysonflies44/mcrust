//! Partial port of `net/minecraft/world/phys/shapes/VoxelShape`
//! — C6, TESTED_PARTIAL. Decompiled individually 2026-12-30.
//! Subset: a shape as a list of AABBs (starter blocks are full
//! cubes or empty, traced C6) + collide(axis, moving, distance)
//! with OG 1e-7 epsilon semantics for box shapes. Discrete
//! voxel-shape internals, join/occlusion, raycast deferred.

use crate::net::minecraft::world::phys::aabb::Aabb;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoxelShape {
    pub boxes: Vec<Aabb>,
}

impl VoxelShape {
    pub fn empty() -> Self {
        Self { boxes: Vec::new() }
    }
    pub fn block() -> Self {
        Self {
            boxes: vec![Aabb::new(0.0, 0.0, 0.0, 1.0, 1.0, 1.0)],
        }
    }
    pub fn create(aabb: Aabb) -> Self {
        Self { boxes: vec![aabb] }
    }
    pub fn is_empty(&self) -> bool {
        self.boxes.is_empty()
    }
    pub fn move_xyz(&self, x: f64, y: f64, z: f64) -> VoxelShape {
        VoxelShape {
            boxes: self.boxes.iter().map(|b| b.move_xyz(x, y, z)).collect(),
        }
    }
    /// OG VoxelShape.collide for box shapes: clamp `distance`
    /// along `axis` (0=X,1=Y,2=Z) so `moving` does not enter
    /// this shape; other axes must overlap with 1e-7 shrink
    /// (OG findIndex(min+1e-7)/findIndex(max-1e-7)).
    pub fn collide(&self, axis: usize, moving: Aabb, distance: f64) -> f64 {
        if self.is_empty() {
            return distance;
        }
        if distance.abs() < 1.0e-7 {
            return 0.0;
        }
        let mut result = distance;
        for shape in &self.boxes {
            // Other-axis overlap test with OG epsilon shrink.
            let mut overlaps = true;
            for other in 0..3 {
                if other == axis {
                    continue;
                }
                if moving.max_axis(other) - 1.0e-7 <= shape.min_axis(other)
                    || moving.min_axis(other) + 1.0e-7 >= shape.max_axis(other)
                {
                    overlaps = false;
                    break;
                }
            }
            if !overlaps {
                continue;
            }
            if distance > 0.0 {
                let gap = shape.min_axis(axis) - moving.max_axis(axis);
                if gap >= -1.0e-7 && gap < result {
                    result = gap.max(0.0);
                }
            } else {
                let gap = shape.max_axis(axis) - moving.min_axis(axis);
                if gap <= 1.0e-7 && gap > result {
                    result = gap.min(0.0);
                }
            }
        }
        result
    }
}

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::world::phys::block_hit_result::BlockHitResult;
use crate::net::minecraft::world::phys::vec3::Vec3;

impl VoxelShape {
    /// OG VoxelShape.clip(from, to, pos): empty -> None; tiny
    /// segment -> None; start inside (test point from +
    /// diff*0.001 inside the shape) -> inside hit facing
    /// opposite the ray; else AABB.clip over the boxes.
    /// Box-list adaptation: OG isFullWide discrete-shape test
    /// reduces to point-in-box for the starter full-cube/empty
    /// shapes (documented in KNOWN_DIFFERENCES.md).
    pub fn clip(&self, from: Vec3, to: Vec3, pos: BlockPos) -> Option<BlockHitResult> {
        if self.is_empty() {
            return None;
        }
        let diff = to.subtract(from);
        if diff.length_sqr() < 1.0e-7 {
            return None;
        }
        let test = from.add(diff.scale(0.001));
        let local = Vec3::new(
            test.x - pos.get_x() as f64,
            test.y - pos.get_y() as f64,
            test.z - pos.get_z() as f64,
        );
        let inside = self.boxes.iter().any(|b| {
            local.x >= b.min_x
                && local.x <= b.max_x
                && local.y >= b.min_y
                && local.y <= b.max_y
                && local.z >= b.min_z
                && local.z <= b.max_z
        });
        if inside {
            let dir = Direction::get_approximate_nearest_f64(diff.x, diff.y, diff.z).get_opposite();
            return Some(BlockHitResult::new(test, dir, pos, true));
        }
        Aabb::clip_boxes(&self.boxes, from, to, pos)
    }
}
