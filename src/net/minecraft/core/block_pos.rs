//! Port of `net/minecraft/core/BlockPos` — C2, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30
//! (tools/evidence_c2.py: CP int 30000000).
//! PACKED_HORIZONTAL_LENGTH = 1 + log2(smallestEncompassingPowerOfTwo(
//! 30000000)) = 1 + log2(33554432) = 26; PACKED_Y_LENGTH = 64 - 52 = 12;
//! X_OFFSET = 38, Z_OFFSET = 12, Y_OFFSET = 0;
//! MAX_HORIZONTAL_COORDINATE = (1<<26)/2 - 1 = 33554431.
//! Inheritance from Vec3i is composition (B2 precedent).
//! Deferred: codecs, clampLocationWithin (Vec3), random*/withinManhattan/
//! neighborColumn/horizontalRays/spiralAround/breadthFirstTraversal/
//! betweenCornersInDirection iterators, rotate (Rotation).

use super::block_pos__mutable_block_pos::MutableBlockPos;
use super::direction::{Axis, Direction};
use super::vec3i::Vec3i;
use crate::net::minecraft::util::mth;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockPos {
    vec: Vec3i,
}

impl BlockPos {
    pub const ZERO: BlockPos = BlockPos::new(0, 0, 0);
    pub const PACKED_HORIZONTAL_LENGTH: i32 = 26;
    pub const PACKED_Y_LENGTH: i32 = 12;
    const PACKED_X_MASK: i64 = (1i64 << Self::PACKED_HORIZONTAL_LENGTH) - 1;
    const PACKED_Y_MASK: i64 = (1i64 << Self::PACKED_Y_LENGTH) - 1;
    const PACKED_Z_MASK: i64 = (1i64 << Self::PACKED_HORIZONTAL_LENGTH) - 1;
    const Y_OFFSET: i32 = 0;
    const Z_OFFSET: i32 = Self::PACKED_Y_LENGTH;
    const X_OFFSET: i32 = Self::PACKED_Y_LENGTH + Self::PACKED_HORIZONTAL_LENGTH;
    pub const MAX_HORIZONTAL_COORDINATE: i32 = (1 << Self::PACKED_HORIZONTAL_LENGTH) / 2 - 1;

    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self {
            vec: Vec3i::new(x, y, z),
        }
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

    pub fn as_vec3i(&self) -> Vec3i {
        self.vec
    }

    pub fn offset_long(block_node: i64, offset: Direction) -> i64 {
        Self::offset_long_xyz(
            block_node,
            offset.get_step_x(),
            offset.get_step_y(),
            offset.get_step_z(),
        )
    }

    pub fn offset_long_xyz(block_node: i64, step_x: i32, step_y: i32, step_z: i32) -> i64 {
        Self::as_long_xyz(
            Self::get_x_long(block_node).wrapping_add(step_x),
            Self::get_y_long(block_node).wrapping_add(step_y),
            Self::get_z_long(block_node).wrapping_add(step_z),
        )
    }

    pub fn get_x_long(block_node: i64) -> i32 {
        (block_node << (64 - Self::X_OFFSET - Self::PACKED_HORIZONTAL_LENGTH)
            >> (64 - Self::PACKED_HORIZONTAL_LENGTH)) as i32
    }

    pub fn get_y_long(block_node: i64) -> i32 {
        (block_node << (64 - Self::PACKED_Y_LENGTH) >> (64 - Self::PACKED_Y_LENGTH)) as i32
    }

    pub fn get_z_long(block_node: i64) -> i32 {
        (block_node << (64 - Self::Z_OFFSET - Self::PACKED_HORIZONTAL_LENGTH)
            >> (64 - Self::PACKED_HORIZONTAL_LENGTH)) as i32
    }

    pub fn of(block_node: i64) -> BlockPos {
        BlockPos::new(
            Self::get_x_long(block_node),
            Self::get_y_long(block_node),
            Self::get_z_long(block_node),
        )
    }

    pub fn containing(x: f64, y: f64, z: f64) -> BlockPos {
        BlockPos::new(mth::floor_f64(x), mth::floor_f64(y), mth::floor_f64(z))
    }

    pub fn min(a: BlockPos, b: BlockPos) -> BlockPos {
        BlockPos::new(
            a.get_x().min(b.get_x()),
            a.get_y().min(b.get_y()),
            a.get_z().min(b.get_z()),
        )
    }

    pub fn max(a: BlockPos, b: BlockPos) -> BlockPos {
        BlockPos::new(
            a.get_x().max(b.get_x()),
            a.get_y().max(b.get_y()),
            a.get_z().max(b.get_z()),
        )
    }

    pub fn as_long(&self) -> i64 {
        Self::as_long_xyz(self.get_x(), self.get_y(), self.get_z())
    }

    pub fn as_long_xyz(x: i32, y: i32, z: i32) -> i64 {
        let mut node: i64 = 0;
        node |= (x as i64 & Self::PACKED_X_MASK) << Self::X_OFFSET;
        node |= (y as i64 & Self::PACKED_Y_MASK) << Self::Y_OFFSET;
        node | (z as i64 & Self::PACKED_Z_MASK) << Self::Z_OFFSET
    }

    pub fn get_flat_index(neighbor_block_node: i64) -> i64 {
        neighbor_block_node & -16i64
    }

    pub fn offset(&self, x: i32, y: i32, z: i32) -> BlockPos {
        if x == 0 && y == 0 && z == 0 {
            *self
        } else {
            BlockPos::new(
                self.get_x().wrapping_add(x),
                self.get_y().wrapping_add(y),
                self.get_z().wrapping_add(z),
            )
        }
    }

    pub fn offset_vec(&self, vec: Vec3i) -> BlockPos {
        self.offset(vec.get_x(), vec.get_y(), vec.get_z())
    }

    pub fn subtract(&self, vec: Vec3i) -> BlockPos {
        self.offset(
            vec.get_x().wrapping_neg(),
            vec.get_y().wrapping_neg(),
            vec.get_z().wrapping_neg(),
        )
    }

    pub fn multiply(&self, scale: i32) -> BlockPos {
        if scale == 1 {
            *self
        } else if scale == 0 {
            Self::ZERO
        } else {
            BlockPos::new(
                self.get_x().wrapping_mul(scale),
                self.get_y().wrapping_mul(scale),
                self.get_z().wrapping_mul(scale),
            )
        }
    }

    pub fn above(&self) -> BlockPos {
        self.relative(Direction::Up)
    }

    pub fn above_steps(&self, steps: i32) -> BlockPos {
        self.relative_steps(Direction::Up, steps)
    }

    pub fn below(&self) -> BlockPos {
        self.relative(Direction::Down)
    }

    pub fn below_steps(&self, steps: i32) -> BlockPos {
        self.relative_steps(Direction::Down, steps)
    }

    pub fn north(&self) -> BlockPos {
        self.relative(Direction::North)
    }

    pub fn north_steps(&self, steps: i32) -> BlockPos {
        self.relative_steps(Direction::North, steps)
    }

    pub fn south(&self) -> BlockPos {
        self.relative(Direction::South)
    }

    pub fn south_steps(&self, steps: i32) -> BlockPos {
        self.relative_steps(Direction::South, steps)
    }

    pub fn west(&self) -> BlockPos {
        self.relative(Direction::West)
    }

    pub fn west_steps(&self, steps: i32) -> BlockPos {
        self.relative_steps(Direction::West, steps)
    }

    pub fn east(&self) -> BlockPos {
        self.relative(Direction::East)
    }

    pub fn east_steps(&self, steps: i32) -> BlockPos {
        self.relative_steps(Direction::East, steps)
    }

    pub fn relative(&self, direction: Direction) -> BlockPos {
        BlockPos::new(
            self.get_x().wrapping_add(direction.get_step_x()),
            self.get_y().wrapping_add(direction.get_step_y()),
            self.get_z().wrapping_add(direction.get_step_z()),
        )
    }

    pub fn relative_steps(&self, direction: Direction, steps: i32) -> BlockPos {
        if steps == 0 {
            *self
        } else {
            BlockPos::new(
                self.get_x()
                    .wrapping_add(direction.get_step_x().wrapping_mul(steps)),
                self.get_y()
                    .wrapping_add(direction.get_step_y().wrapping_mul(steps)),
                self.get_z()
                    .wrapping_add(direction.get_step_z().wrapping_mul(steps)),
            )
        }
    }

    pub fn relative_axis(&self, axis: Axis, steps: i32) -> BlockPos {
        if steps == 0 {
            return *self;
        }
        let x_step = if axis == Axis::X { steps } else { 0 };
        let y_step = if axis == Axis::Y { steps } else { 0 };
        let z_step = if axis == Axis::Z { steps } else { 0 };
        BlockPos::new(
            self.get_x().wrapping_add(x_step),
            self.get_y().wrapping_add(y_step),
            self.get_z().wrapping_add(z_step),
        )
    }

    pub fn cross(&self, up_vector: Vec3i) -> BlockPos {
        BlockPos::new(
            self.get_y()
                .wrapping_mul(up_vector.get_z())
                .wrapping_sub(self.get_z().wrapping_mul(up_vector.get_y())),
            self.get_z()
                .wrapping_mul(up_vector.get_x())
                .wrapping_sub(self.get_x().wrapping_mul(up_vector.get_z())),
            self.get_x()
                .wrapping_mul(up_vector.get_y())
                .wrapping_sub(self.get_y().wrapping_mul(up_vector.get_x())),
        )
    }

    pub fn at_y(&self, y: i32) -> BlockPos {
        BlockPos::new(self.get_x(), y, self.get_z())
    }

    pub fn immutable(&self) -> BlockPos {
        *self
    }

    pub fn mutable(&self) -> MutableBlockPos {
        MutableBlockPos::new(self.get_x(), self.get_y(), self.get_z())
    }

    /// `betweenClosed(a, b)`: x fastest, then y, then z (BlockPos$4).
    /// OG yields a reused MutableBlockPos cursor; Rust yields copies
    /// (documented adaptation, same sequence).
    pub fn between_closed(a: BlockPos, b: BlockPos) -> BetweenClosedIter {
        Self::between_closed_xyz(
            a.get_x().min(b.get_x()),
            a.get_y().min(b.get_y()),
            a.get_z().min(b.get_z()),
            a.get_x().max(b.get_x()),
            a.get_y().max(b.get_y()),
            a.get_z().max(b.get_z()),
        )
    }

    pub fn between_closed_xyz(
        min_x: i32,
        min_y: i32,
        min_z: i32,
        max_x: i32,
        max_y: i32,
        max_z: i32,
    ) -> BetweenClosedIter {
        let width = max_x.wrapping_sub(min_x).wrapping_add(1);
        let height = max_y.wrapping_sub(min_y).wrapping_add(1);
        let depth = max_z.wrapping_sub(min_z).wrapping_add(1);
        BetweenClosedIter {
            index: 0,
            end: width.wrapping_mul(height).wrapping_mul(depth),
            width,
            height,
            min_x,
            min_y,
            min_z,
        }
    }
}

pub struct BetweenClosedIter {
    index: i32,
    end: i32,
    width: i32,
    height: i32,
    min_x: i32,
    min_y: i32,
    min_z: i32,
}

impl Iterator for BetweenClosedIter {
    type Item = BlockPos;

    fn next(&mut self) -> Option<BlockPos> {
        if self.index == self.end {
            return None;
        }
        let x = self.index % self.width;
        let slice = self.index / self.width;
        let y = slice % self.height;
        let z = slice / self.height;
        self.index += 1;
        Some(BlockPos::new(
            self.min_x.wrapping_add(x),
            self.min_y.wrapping_add(y),
            self.min_z.wrapping_add(z),
        ))
    }
}

impl std::fmt::Display for BlockPos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "BlockPos{{x={}, y={}, z={}}}",
            self.get_x(),
            self.get_y(),
            self.get_z()
        )
    }
}
