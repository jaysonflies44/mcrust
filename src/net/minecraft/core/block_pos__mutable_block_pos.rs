//! Port of `net/minecraft/core/BlockPos$MutableBlockPos` — C2,
//! TESTED_PARTIAL. Decompiled individually 2026-12-30.
//! Deferred: set(AxisCycle,...), rotate (Rotation).

use super::block_pos::BlockPos;
use super::direction::{Axis, Direction};
use super::vec3i::Vec3i;
use crate::net::minecraft::util::mth;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MutableBlockPos {
    vec: Vec3i,
}

impl MutableBlockPos {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self {
            vec: Vec3i::new(x, y, z),
        }
    }

    pub fn new_f64(x: f64, y: f64, z: f64) -> Self {
        Self::new(mth::floor_f64(x), mth::floor_f64(y), mth::floor_f64(z))
    }

    pub fn get_x(&self) -> i32 {
        self.vec.get_x()
    }

    pub fn get_y(&self) -> i32 {
        self.vec.get_y()
    }

    pub fn get_z(&self) -> i32 {
        self.vec.get_z()
    }

    pub fn offset(&self, x: i32, y: i32, z: i32) -> BlockPos {
        self.immutable().offset(x, y, z)
    }

    pub fn multiply(&self, scale: i32) -> BlockPos {
        self.immutable().multiply(scale)
    }

    pub fn relative_steps(&self, direction: Direction, steps: i32) -> BlockPos {
        self.immutable().relative_steps(direction, steps)
    }

    pub fn relative_axis(&self, axis: Axis, steps: i32) -> BlockPos {
        self.immutable().relative_axis(axis, steps)
    }

    pub fn set(&mut self, x: i32, y: i32, z: i32) -> &mut Self {
        self.vec.set_x(x);
        self.vec.set_y(y);
        self.vec.set_z(z);
        self
    }

    pub fn set_f64(&mut self, x: f64, y: f64, z: f64) -> &mut Self {
        self.set(mth::floor_f64(x), mth::floor_f64(y), mth::floor_f64(z))
    }

    pub fn set_vec(&mut self, vec: Vec3i) -> &mut Self {
        self.set(vec.get_x(), vec.get_y(), vec.get_z())
    }

    pub fn set_long(&mut self, pos: i64) -> &mut Self {
        self.set(
            BlockPos::get_x_long(pos),
            BlockPos::get_y_long(pos),
            BlockPos::get_z_long(pos),
        )
    }

    pub fn set_with_offset_direction(&mut self, pos: Vec3i, direction: Direction) -> &mut Self {
        self.set(
            pos.get_x().wrapping_add(direction.get_step_x()),
            pos.get_y().wrapping_add(direction.get_step_y()),
            pos.get_z().wrapping_add(direction.get_step_z()),
        )
    }

    pub fn set_with_offset_xyz(&mut self, pos: Vec3i, x: i32, y: i32, z: i32) -> &mut Self {
        self.set(
            pos.get_x().wrapping_add(x),
            pos.get_y().wrapping_add(y),
            pos.get_z().wrapping_add(z),
        )
    }

    pub fn set_with_offset_vec(&mut self, pos: Vec3i, offset: Vec3i) -> &mut Self {
        self.set(
            pos.get_x().wrapping_add(offset.get_x()),
            pos.get_y().wrapping_add(offset.get_y()),
            pos.get_z().wrapping_add(offset.get_z()),
        )
    }

    pub fn move_direction(&mut self, direction: Direction) -> &mut Self {
        self.move_direction_steps(direction, 1)
    }

    pub fn move_direction_steps(&mut self, direction: Direction, steps: i32) -> &mut Self {
        self.set(
            self.get_x()
                .wrapping_add(direction.get_step_x().wrapping_mul(steps)),
            self.get_y()
                .wrapping_add(direction.get_step_y().wrapping_mul(steps)),
            self.get_z()
                .wrapping_add(direction.get_step_z().wrapping_mul(steps)),
        )
    }

    pub fn move_xyz(&mut self, x: i32, y: i32, z: i32) -> &mut Self {
        self.set(
            self.get_x().wrapping_add(x),
            self.get_y().wrapping_add(y),
            self.get_z().wrapping_add(z),
        )
    }

    pub fn move_vec(&mut self, pos: Vec3i) -> &mut Self {
        self.set(
            self.get_x().wrapping_add(pos.get_x()),
            self.get_y().wrapping_add(pos.get_y()),
            self.get_z().wrapping_add(pos.get_z()),
        )
    }

    pub fn clamp(&mut self, axis: Axis, minimum: i32, maximum: i32) -> &mut Self {
        match axis {
            Axis::X => {
                let x = self.get_x().clamp(minimum, maximum);
                self.set(x, self.get_y(), self.get_z())
            }
            Axis::Y => {
                let y = self.get_y().clamp(minimum, maximum);
                self.set(self.get_x(), y, self.get_z())
            }
            Axis::Z => {
                let z = self.get_z().clamp(minimum, maximum);
                self.set(self.get_x(), self.get_y(), z)
            }
        }
    }

    pub fn set_x(&mut self, x: i32) -> &mut Self {
        self.vec.set_x(x);
        self
    }

    pub fn set_y(&mut self, y: i32) -> &mut Self {
        self.vec.set_y(y);
        self
    }

    pub fn set_z(&mut self, z: i32) -> &mut Self {
        self.vec.set_z(z);
        self
    }

    pub fn immutable(&self) -> BlockPos {
        BlockPos::new(self.get_x(), self.get_y(), self.get_z())
    }
}
