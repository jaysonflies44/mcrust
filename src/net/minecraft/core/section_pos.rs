//! Port of `net/minecraft/core/SectionPos` — C2, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30
//! (tools/evidence_c2.py: CP longs 4194303/1048575/-1048576).
//! SECTION_BITS=4, SECTION_SIZE=16, SECTION_BLOCK_COUNT=4096,
//! SECTION_MASK=15, SECTION_HALF_SIZE=8, SECTION_MAX_INDEX=15;
//! packed lengths X=22, Y=20, Z=22; offsets Y=0, Z=20, X=42;
//! relative shifts X=8, Y=0, Z=4.
//! Deferred: STREAM_CODEC, of(EntityAccess), bottomOf (ChunkAccess
//! wiring in chunk_access), blocksInside/cube/aroundChunk streams
//! (between_closed_xyz iterator covers the same sequence).

use super::block_pos::{BetweenClosedIter, BlockPos};
use super::direction::Direction;
use super::vec3i::Vec3i;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SectionPos {
    vec: Vec3i,
}

impl SectionPos {
    pub const SECTION_BITS: i32 = 4;
    pub const SECTION_SIZE: i32 = 16;
    pub const SECTION_BLOCK_COUNT: i32 = 4096;
    pub const SECTION_MASK: i32 = 15;
    pub const SECTION_HALF_SIZE: i32 = 8;
    pub const SECTION_MAX_INDEX: i32 = 15;
    const PACKED_X_LENGTH: i32 = 22;
    const PACKED_Y_LENGTH: i32 = 20;
    const PACKED_Z_LENGTH: i32 = 22;
    const PACKED_X_MASK: i64 = 4194303;
    const PACKED_Y_MASK: i64 = 1048575;
    const PACKED_Z_MASK: i64 = 4194303;
    const Y_OFFSET: i32 = 0;
    const Z_OFFSET: i32 = 20;
    const X_OFFSET: i32 = 42;

    pub fn of_xyz(x: i32, y: i32, z: i32) -> SectionPos {
        SectionPos {
            vec: Vec3i::new(x, y, z),
        }
    }

    pub fn of_block_pos(pos: BlockPos) -> SectionPos {
        SectionPos::of_xyz(
            Self::block_to_section_coord(pos.get_x()),
            Self::block_to_section_coord(pos.get_y()),
            Self::block_to_section_coord(pos.get_z()),
        )
    }

    pub fn of_chunk_pos(pos: ChunkPos, section_y: i32) -> SectionPos {
        SectionPos::of_xyz(pos.x(), section_y, pos.z())
    }

    pub fn of_long(section_node: i64) -> SectionPos {
        SectionPos::of_xyz(
            Self::x_long(section_node),
            Self::y_long(section_node),
            Self::z_long(section_node),
        )
    }

    pub fn offset_long(section_node: i64, offset: Direction) -> i64 {
        Self::offset_long_xyz(
            section_node,
            offset.get_step_x(),
            offset.get_step_y(),
            offset.get_step_z(),
        )
    }

    pub fn offset_long_xyz(section_node: i64, step_x: i32, step_y: i32, step_z: i32) -> i64 {
        Self::as_long_xyz(
            Self::x_long(section_node).wrapping_add(step_x),
            Self::y_long(section_node).wrapping_add(step_y),
            Self::z_long(section_node).wrapping_add(step_z),
        )
    }

    pub fn pos_to_section_coord(pos: f64) -> i32 {
        Self::block_to_section_coord(mth::floor_f64(pos))
    }

    pub fn block_to_section_coord(block_coord: i32) -> i32 {
        block_coord >> 4
    }

    pub fn block_to_section_coord_f64(coord: f64) -> i32 {
        mth::floor_f64(coord) >> 4
    }

    pub fn section_relative(block_coord: i32) -> i32 {
        block_coord & 15
    }

    pub fn section_relative_pos(pos: BlockPos) -> i16 {
        let x = Self::section_relative(pos.get_x());
        let y = Self::section_relative(pos.get_y());
        let z = Self::section_relative(pos.get_z());
        (x << 8 | z << 4 | y) as i16
    }

    pub fn section_relative_x(relative: i16) -> i32 {
        (relative as u16 as i32) >> 8 & 15
    }

    pub fn section_relative_y(relative: i16) -> i32 {
        (relative as u16 as i32) & 15
    }

    pub fn section_relative_z(relative: i16) -> i32 {
        (relative as u16 as i32) >> 4 & 15
    }

    pub fn relative_to_block_x(&self, relative: i16) -> i32 {
        self.min_block_x() + Self::section_relative_x(relative)
    }

    pub fn relative_to_block_y(&self, relative: i16) -> i32 {
        self.min_block_y() + Self::section_relative_y(relative)
    }

    pub fn relative_to_block_z(&self, relative: i16) -> i32 {
        self.min_block_z() + Self::section_relative_z(relative)
    }

    pub fn relative_to_block_pos(&self, relative: i16) -> BlockPos {
        BlockPos::new(
            self.relative_to_block_x(relative),
            self.relative_to_block_y(relative),
            self.relative_to_block_z(relative),
        )
    }

    pub fn section_to_block_coord(section_coord: i32) -> i32 {
        section_coord << 4
    }

    pub fn section_to_block_coord_offset(section_coord: i32, offset: i32) -> i32 {
        Self::section_to_block_coord(section_coord).wrapping_add(offset)
    }

    pub fn x_long(section_node: i64) -> i32 {
        (section_node >> 42) as i32
    }

    pub fn y_long(section_node: i64) -> i32 {
        (section_node << 44 >> 44) as i32
    }

    pub fn z_long(section_node: i64) -> i32 {
        (section_node << 22 >> 42) as i32
    }

    pub fn x(&self) -> i32 {
        self.vec.get_x()
    }

    pub fn y(&self) -> i32 {
        self.vec.get_y()
    }

    pub fn z(&self) -> i32 {
        self.vec.get_z()
    }

    pub fn min_block_x(&self) -> i32 {
        Self::section_to_block_coord(self.x())
    }

    pub fn min_block_y(&self) -> i32 {
        Self::section_to_block_coord(self.y())
    }

    pub fn min_block_z(&self) -> i32 {
        Self::section_to_block_coord(self.z())
    }

    pub fn max_block_x(&self) -> i32 {
        Self::section_to_block_coord_offset(self.x(), 15)
    }

    pub fn max_block_y(&self) -> i32 {
        Self::section_to_block_coord_offset(self.y(), 15)
    }

    pub fn max_block_z(&self) -> i32 {
        Self::section_to_block_coord_offset(self.z(), 15)
    }

    pub fn block_to_section(block_node: i64) -> i64 {
        Self::as_long_xyz(
            Self::block_to_section_coord(BlockPos::get_x_long(block_node)),
            Self::block_to_section_coord(BlockPos::get_y_long(block_node)),
            Self::block_to_section_coord(BlockPos::get_z_long(block_node)),
        )
    }

    pub fn get_zero_node_xz(x: i32, z: i32) -> i64 {
        Self::get_zero_node(Self::as_long_xyz(x, 0, z))
    }

    pub fn get_zero_node(section_node: i64) -> i64 {
        section_node & -1048576i64
    }

    pub fn section_to_chunk(section_node: i64) -> i64 {
        ChunkPos::pack_xyz(Self::x_long(section_node), Self::z_long(section_node))
    }

    pub fn origin(&self) -> BlockPos {
        BlockPos::new(
            Self::section_to_block_coord(self.x()),
            Self::section_to_block_coord(self.y()),
            Self::section_to_block_coord(self.z()),
        )
    }

    pub fn center(&self) -> BlockPos {
        self.origin().offset(8, 8, 8)
    }

    pub fn chunk(&self) -> ChunkPos {
        ChunkPos::new(self.x(), self.z())
    }

    pub fn as_long_block_pos(pos: BlockPos) -> i64 {
        Self::as_long_xyz(
            Self::block_to_section_coord(pos.get_x()),
            Self::block_to_section_coord(pos.get_y()),
            Self::block_to_section_coord(pos.get_z()),
        )
    }

    pub fn as_long_xyz(x: i32, y: i32, z: i32) -> i64 {
        let mut node: i64 = 0;
        node |= (x as i64 & Self::PACKED_X_MASK) << Self::X_OFFSET;
        node |= (y as i64 & Self::PACKED_Y_MASK) << Self::Y_OFFSET;
        node | (z as i64 & Self::PACKED_Z_MASK) << Self::Z_OFFSET
    }

    pub fn as_long(&self) -> i64 {
        Self::as_long_xyz(self.x(), self.y(), self.z())
    }

    pub fn offset(&self, x: i32, y: i32, z: i32) -> SectionPos {
        if x == 0 && y == 0 && z == 0 {
            *self
        } else {
            SectionPos::of_xyz(
                self.x().wrapping_add(x),
                self.y().wrapping_add(y),
                self.z().wrapping_add(z),
            )
        }
    }

    /// `blocksInside()` sequence via BlockPos.betweenClosed.
    pub fn blocks_inside(&self) -> BetweenClosedIter {
        BlockPos::between_closed_xyz(
            self.min_block_x(),
            self.min_block_y(),
            self.min_block_z(),
            self.max_block_x(),
            self.max_block_y(),
            self.max_block_z(),
        )
    }

    pub fn around_and_at_block_pos(
        block_x: i32,
        block_y: i32,
        block_z: i32,
        section_consumer: &mut dyn FnMut(i64),
    ) {
        let min_section_x = Self::block_to_section_coord(block_x.wrapping_sub(1));
        let max_section_x = Self::block_to_section_coord(block_x.wrapping_add(1));
        let min_section_y = Self::block_to_section_coord(block_y.wrapping_sub(1));
        let max_section_y = Self::block_to_section_coord(block_y.wrapping_add(1));
        let min_section_z = Self::block_to_section_coord(block_z.wrapping_sub(1));
        let max_section_z = Self::block_to_section_coord(block_z.wrapping_add(1));
        if min_section_x == max_section_x
            && min_section_y == max_section_y
            && min_section_z == max_section_z
        {
            section_consumer(Self::as_long_xyz(
                min_section_x,
                min_section_y,
                min_section_z,
            ));
        } else {
            for section_x in min_section_x..=max_section_x {
                for section_y in min_section_y..=max_section_y {
                    for section_z in min_section_z..=max_section_z {
                        section_consumer(Self::as_long_xyz(section_x, section_y, section_z));
                    }
                }
            }
        }
    }
}

// Keep packed-length constants referenced (OG private fields).
const _: i32 =
    SectionPos::PACKED_X_LENGTH + SectionPos::PACKED_Y_LENGTH + SectionPos::PACKED_Z_LENGTH;
