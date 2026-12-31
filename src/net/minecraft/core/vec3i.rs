//! Port of `net/minecraft/core/Vec3i` — C2, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30.
//! hashCode `(y + z*31)*31 + x`; compareTo orders y, then z, then x
//! (subtraction, Java wrapping). Deferred: CODEC/STREAM_CODEC/
//! offsetCodec, closerToCenterThan/distToCenterSqr(Position) and
//! toMutable (JOML) — f64 coordinate forms are ported.

use super::direction::{Axis, Direction};
use crate::net::minecraft::util::mth;
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Vec3i {
    x: i32,
    y: i32,
    z: i32,
}

impl Vec3i {
    pub const ZERO: Vec3i = Vec3i::new(0, 0, 0);

    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// Java `hashCode()`.
    pub fn hash_code(&self) -> i32 {
        (self.y.wrapping_add(self.z.wrapping_mul(31)))
            .wrapping_mul(31)
            .wrapping_add(self.x)
    }

    pub fn get_x(&self) -> i32 {
        self.x
    }

    pub fn get_y(&self) -> i32 {
        self.y
    }

    pub fn get_z(&self) -> i32 {
        self.z
    }

    pub(crate) fn set_x(&mut self, x: i32) {
        self.x = x;
    }

    pub(crate) fn set_y(&mut self, y: i32) {
        self.y = y;
    }

    pub(crate) fn set_z(&mut self, z: i32) {
        self.z = z;
    }

    pub fn offset(&self, x: i32, y: i32, z: i32) -> Vec3i {
        if x == 0 && y == 0 && z == 0 {
            *self
        } else {
            Vec3i::new(
                self.x.wrapping_add(x),
                self.y.wrapping_add(y),
                self.z.wrapping_add(z),
            )
        }
    }

    pub fn offset_vec(&self, vec: Vec3i) -> Vec3i {
        self.offset(vec.x, vec.y, vec.z)
    }

    pub fn subtract(&self, vec: Vec3i) -> Vec3i {
        self.offset(
            vec.x.wrapping_neg(),
            vec.y.wrapping_neg(),
            vec.z.wrapping_neg(),
        )
    }

    pub fn multiply(&self, scale: i32) -> Vec3i {
        if scale == 1 {
            *self
        } else if scale == 0 {
            Self::ZERO
        } else {
            Vec3i::new(
                self.x.wrapping_mul(scale),
                self.y.wrapping_mul(scale),
                self.z.wrapping_mul(scale),
            )
        }
    }

    pub fn multiply_xyz(&self, x_scale: i32, y_scale: i32, z_scale: i32) -> Vec3i {
        Vec3i::new(
            self.x.wrapping_mul(x_scale),
            self.y.wrapping_mul(y_scale),
            self.z.wrapping_mul(z_scale),
        )
    }

    pub fn above(&self) -> Vec3i {
        self.above_steps(1)
    }

    pub fn above_steps(&self, steps: i32) -> Vec3i {
        self.relative_steps(Direction::Up, steps)
    }

    pub fn below(&self) -> Vec3i {
        self.below_steps(1)
    }

    pub fn below_steps(&self, steps: i32) -> Vec3i {
        self.relative_steps(Direction::Down, steps)
    }

    pub fn north(&self) -> Vec3i {
        self.north_steps(1)
    }

    pub fn north_steps(&self, steps: i32) -> Vec3i {
        self.relative_steps(Direction::North, steps)
    }

    pub fn south(&self) -> Vec3i {
        self.south_steps(1)
    }

    pub fn south_steps(&self, steps: i32) -> Vec3i {
        self.relative_steps(Direction::South, steps)
    }

    pub fn west(&self) -> Vec3i {
        self.west_steps(1)
    }

    pub fn west_steps(&self, steps: i32) -> Vec3i {
        self.relative_steps(Direction::West, steps)
    }

    pub fn east(&self) -> Vec3i {
        self.east_steps(1)
    }

    pub fn east_steps(&self, steps: i32) -> Vec3i {
        self.relative_steps(Direction::East, steps)
    }

    pub fn relative(&self, direction: Direction) -> Vec3i {
        self.relative_steps(direction, 1)
    }

    pub fn relative_steps(&self, direction: Direction, steps: i32) -> Vec3i {
        if steps == 0 {
            *self
        } else {
            Vec3i::new(
                self.x
                    .wrapping_add(direction.get_step_x().wrapping_mul(steps)),
                self.y
                    .wrapping_add(direction.get_step_y().wrapping_mul(steps)),
                self.z
                    .wrapping_add(direction.get_step_z().wrapping_mul(steps)),
            )
        }
    }

    pub fn relative_axis(&self, axis: Axis, steps: i32) -> Vec3i {
        if steps == 0 {
            return *self;
        }
        let x_step = if axis == Axis::X { steps } else { 0 };
        let y_step = if axis == Axis::Y { steps } else { 0 };
        let z_step = if axis == Axis::Z { steps } else { 0 };
        Vec3i::new(
            self.x.wrapping_add(x_step),
            self.y.wrapping_add(y_step),
            self.z.wrapping_add(z_step),
        )
    }

    pub fn cross(&self, up_vector: Vec3i) -> Vec3i {
        Vec3i::new(
            self.y
                .wrapping_mul(up_vector.z)
                .wrapping_sub(self.z.wrapping_mul(up_vector.y)),
            self.z
                .wrapping_mul(up_vector.x)
                .wrapping_sub(self.x.wrapping_mul(up_vector.z)),
            self.x
                .wrapping_mul(up_vector.y)
                .wrapping_sub(self.y.wrapping_mul(up_vector.x)),
        )
    }

    pub fn closer_than(&self, pos: Vec3i, distance: f64) -> bool {
        self.dist_sqr(pos) < mth::square_f64(distance)
    }

    pub fn dist_sqr(&self, pos: Vec3i) -> f64 {
        self.dist_to_low_corner_sqr(pos.x as f64, pos.y as f64, pos.z as f64)
    }

    pub fn dist_to_center_sqr(&self, x: f64, y: f64, z: f64) -> f64 {
        let dx = self.x as f64 + 0.5 - x;
        let dy = self.y as f64 + 0.5 - y;
        let dz = self.z as f64 + 0.5 - z;
        dx * dx + dy * dy + dz * dz
    }

    pub fn dist_to_low_corner_sqr(&self, x: f64, y: f64, z: f64) -> f64 {
        let dx = self.x as f64 - x;
        let dy = self.y as f64 - y;
        let dz = self.z as f64 - z;
        dx * dx + dy * dy + dz * dz
    }

    pub fn dist_manhattan(&self, pos: Vec3i) -> i32 {
        let xd = (pos.x.wrapping_sub(self.x) as f32).abs();
        let yd = (pos.y.wrapping_sub(self.y) as f32).abs();
        let zd = (pos.z.wrapping_sub(self.z) as f32).abs();
        (xd + yd + zd) as i32
    }

    pub fn dist_chessboard(&self, pos: Vec3i) -> i32 {
        let xd = self.x.wrapping_sub(pos.x).abs();
        let yd = self.y.wrapping_sub(pos.y).abs();
        let zd = self.z.wrapping_sub(pos.z).abs();
        xd.max(yd).max(zd)
    }

    pub fn differs_horizontally(&self, pos: Vec3i) -> bool {
        self.x != pos.x || self.z != pos.z
    }

    pub fn get(&self, axis: Axis) -> i32 {
        axis.choose(self.x, self.y, self.z)
    }

    pub fn to_short_string(&self) -> String {
        format!("{}, {}, {}", self.x, self.y, self.z)
    }
}

impl PartialOrd for Vec3i {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Vec3i {
    /// Java `compareTo`: y, then z, then x, by subtraction (wrapping).
    fn cmp(&self, other: &Self) -> Ordering {
        let d = if self.y == other.y {
            if self.z == other.z {
                self.x.wrapping_sub(other.x)
            } else {
                self.z.wrapping_sub(other.z)
            }
        } else {
            self.y.wrapping_sub(other.y)
        };
        d.cmp(&0)
    }
}

impl std::fmt::Display for Vec3i {
    /// Guava MoreObjects.toStringHelper format: `Vec3i{x=1, y=2, z=3}`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Vec3i{{x={}, y={}, z={}}}", self.x, self.y, self.z)
    }
}
