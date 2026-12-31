//! Partial port of `net/minecraft/world/phys/AABB` — C6,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. Subset: min/max fields, move, expandTowards,
//! inflate/deflate, intersects, getSize, min/max(axis).
//! C7 adds clip/getDirection/clipPoint + distanceToSqr
//! (OG AABB raycast, evidence_c7.py). Builder deferred.

use super::vec3::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min_x: f64,
    pub min_y: f64,
    pub min_z: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub max_z: f64,
}

impl Aabb {
    pub fn new(min_x: f64, min_y: f64, min_z: f64, max_x: f64, max_y: f64, max_z: f64) -> Self {
        Self {
            min_x: min_x.min(max_x),
            min_y: min_y.min(max_y),
            min_z: min_z.min(max_z),
            max_x: min_x.max(max_x),
            max_y: min_y.max(max_y),
            max_z: min_z.max(max_z),
        }
    }
    pub fn of_size(center: Vec3, x_size: f64, y_size: f64, z_size: f64) -> Self {
        Self::new(
            center.x - x_size / 2.0,
            center.y - y_size / 2.0,
            center.z - z_size / 2.0,
            center.x + x_size / 2.0,
            center.y + y_size / 2.0,
            center.z + z_size / 2.0,
        )
    }
    pub fn move_xyz(self, x: f64, y: f64, z: f64) -> Aabb {
        Aabb {
            min_x: self.min_x + x,
            min_y: self.min_y + y,
            min_z: self.min_z + z,
            max_x: self.max_x + x,
            max_y: self.max_y + y,
            max_z: self.max_z + z,
        }
    }
    pub fn move_vec(self, v: Vec3) -> Aabb {
        self.move_xyz(v.x, v.y, v.z)
    }
    pub fn expand_towards(self, x: f64, y: f64, z: f64) -> Aabb {
        Aabb {
            min_x: if x < 0.0 { self.min_x + x } else { self.min_x },
            min_y: if y < 0.0 { self.min_y + y } else { self.min_y },
            min_z: if z < 0.0 { self.min_z + z } else { self.min_z },
            max_x: if x > 0.0 { self.max_x + x } else { self.max_x },
            max_y: if y > 0.0 { self.max_y + y } else { self.max_y },
            max_z: if z > 0.0 { self.max_z + z } else { self.max_z },
        }
    }
    pub fn expand_towards_vec(self, v: Vec3) -> Aabb {
        self.expand_towards(v.x, v.y, v.z)
    }
    pub fn inflate(self, x: f64, y: f64, z: f64) -> Aabb {
        Aabb {
            min_x: self.min_x - x,
            min_y: self.min_y - y,
            min_z: self.min_z - z,
            max_x: self.max_x + x,
            max_y: self.max_y + y,
            max_z: self.max_z + z,
        }
    }
    pub fn deflate(self, x: f64, y: f64, z: f64) -> Aabb {
        self.inflate(-x, -y, -z)
    }
    pub fn intersects(self, o: Aabb) -> bool {
        self.min_x < o.max_x
            && self.max_x > o.min_x
            && self.min_y < o.max_y
            && self.max_y > o.min_y
            && self.min_z < o.max_z
            && self.max_z > o.min_z
    }
    pub fn min_axis(self, axis: usize) -> f64 {
        [self.min_x, self.min_y, self.min_z][axis]
    }
    pub fn max_axis(self, axis: usize) -> f64 {
        [self.max_x, self.max_y, self.max_z][axis]
    }
    pub fn get_xsize(self) -> f64 {
        self.max_x - self.min_x
    }
    pub fn get_ysize(self) -> f64 {
        self.max_y - self.min_y
    }
    pub fn get_zsize(self) -> f64 {
        self.max_z - self.min_z
    }
}

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::world::phys::block_hit_result::BlockHitResult;

impl Aabb {
    /// OG AABB.distanceToSqr(Vec3): squared distance from point
    /// to box (0 inside).
    pub fn distance_to_sqr(self, point: Vec3) -> f64 {
        let dx = (self.min_x - point.x).max(point.x - self.max_x).max(0.0);
        let dy = (self.min_y - point.y).max(point.y - self.max_y).max(0.0);
        let dz = (self.min_z - point.z).max(point.z - self.max_z).max(0.0);
        dx * dx + dy * dy + dz * dz
    }
    /// OG AABB.clip(Vec3, Vec3): entry point or None.
    pub fn clip(self, from: Vec3, to: Vec3) -> Option<Vec3> {
        let d = to.subtract(from);
        let mut scale = 1.0f64;
        let dir = Self::get_direction(
            self.min_x, self.min_y, self.min_z, self.max_x, self.max_y, self.max_z, from, d,
            &mut scale,
        );
        dir.map(|_| from.add(d.scale(scale)))
    }
    /// OG AABB.clip(Iterable<AABB>, from, to, pos): nearest face
    /// hit across boxes moved by pos; strict 0 < s < scale.
    pub fn clip_boxes(
        boxes: &[Aabb],
        from: Vec3,
        to: Vec3,
        pos: BlockPos,
    ) -> Option<BlockHitResult> {
        let d = to.subtract(from);
        let mut scale = 1.0f64;
        let mut direction: Option<Direction> = None;
        for b in boxes {
            let moved = b.move_xyz(pos.get_x() as f64, pos.get_y() as f64, pos.get_z() as f64);
            if let Some(dir) = Self::get_direction(
                moved.min_x,
                moved.min_y,
                moved.min_z,
                moved.max_x,
                moved.max_y,
                moved.max_z,
                from,
                d,
                &mut scale,
            ) {
                direction = Some(dir);
            }
        }
        direction.map(|dir| BlockHitResult::new(from.add(d.scale(scale)), dir, pos, false))
    }
    /// OG AABB.getDirection: entry face per axis in X,Y,Z order;
    /// only faces the ray approaches (dx>1e-7 -> WEST, ...).
    #[allow(clippy::too_many_arguments)]
    fn get_direction(
        min_x: f64,
        min_y: f64,
        min_z: f64,
        max_x: f64,
        max_y: f64,
        max_z: f64,
        from: Vec3,
        d: Vec3,
        scale: &mut f64,
    ) -> Option<Direction> {
        let mut direction = None;
        if d.x > 1.0e-7 {
            direction = Self::clip_point(
                scale,
                direction,
                d.x,
                d.y,
                d.z,
                min_x,
                min_y,
                max_y,
                min_z,
                max_z,
                Direction::West,
                from.x,
                from.y,
                from.z,
            );
        } else if d.x < -1.0e-7 {
            direction = Self::clip_point(
                scale,
                direction,
                d.x,
                d.y,
                d.z,
                max_x,
                min_y,
                max_y,
                min_z,
                max_z,
                Direction::East,
                from.x,
                from.y,
                from.z,
            );
        }
        if d.y > 1.0e-7 {
            direction = Self::clip_point(
                scale,
                direction,
                d.y,
                d.z,
                d.x,
                min_y,
                min_z,
                max_z,
                min_x,
                max_x,
                Direction::Down,
                from.y,
                from.z,
                from.x,
            );
        } else if d.y < -1.0e-7 {
            direction = Self::clip_point(
                scale,
                direction,
                d.y,
                d.z,
                d.x,
                max_y,
                min_z,
                max_z,
                min_x,
                max_x,
                Direction::Up,
                from.y,
                from.z,
                from.x,
            );
        }
        if d.z > 1.0e-7 {
            direction = Self::clip_point(
                scale,
                direction,
                d.z,
                d.x,
                d.y,
                min_z,
                min_x,
                max_x,
                min_y,
                max_y,
                Direction::North,
                from.z,
                from.x,
                from.y,
            );
        } else if d.z < -1.0e-7 {
            direction = Self::clip_point(
                scale,
                direction,
                d.z,
                d.x,
                d.y,
                max_z,
                min_x,
                max_x,
                min_y,
                max_y,
                Direction::South,
                from.z,
                from.x,
                from.y,
            );
        }
        direction
    }
    /// OG AABB.clipPoint: accept iff 0 < s < scale and the
    /// interpolated other-axis coords are within the face
    /// expanded by 1e-7.
    #[allow(clippy::too_many_arguments)]
    fn clip_point(
        scale: &mut f64,
        direction: Option<Direction>,
        da: f64,
        db: f64,
        dc: f64,
        point: f64,
        min_b: f64,
        max_b: f64,
        min_c: f64,
        max_c: f64,
        face: Direction,
        from_a: f64,
        from_b: f64,
        from_c: f64,
    ) -> Option<Direction> {
        let s = (point - from_a) / da;
        if s <= 0.0 || s >= *scale {
            return direction;
        }
        let pb = from_b + s * db;
        let pc = from_c + s * dc;
        if pb > min_b - 1.0e-7 && pb < max_b + 1.0e-7 && pc > min_c - 1.0e-7 && pc < max_c + 1.0e-7
        {
            *scale = s;
            Some(face)
        } else {
            direction
        }
    }
}
