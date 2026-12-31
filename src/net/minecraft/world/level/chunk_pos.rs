//! Port of `net/minecraft/world/level/ChunkPos` (record) — C2,
//! TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30
//! (tools/evidence_c2.py: CP ints 1664525/1013904223/-559038737/
//! 1875066/1056, long 4294967295).
//! SAFETY_MARGIN=1056, INVALID_CHUNK_POS=pack(1875066,1875066),
//! COORD_BITS=32, REGION_BITS=5, REGION_SIZE=32, REGION_MAX_INDEX=31,
//! HASH_A=1664525, HASH_C=1013904223, HASH_Z_XOR=-559038737.
//! Deferred: codecs, isValid (bound is ChunkPyramid.
//! MAX_CHUNK_COORDINATE_VALUE, accumulated-dependency derived;
//! ChunkPyramid not ported), rangeClosed stream.

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::util::mth;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ChunkPos {
    x: i32,
    z: i32,
}

impl ChunkPos {
    const SAFETY_MARGIN: i32 = 1056;
    pub const INVALID_CHUNK_POS: i64 = Self::pack_xyz(1875066, 1875066);
    pub const ZERO: ChunkPos = ChunkPos::new(0, 0);
    const COORD_BITS: i64 = 32;
    const COORD_MASK: i64 = 4294967295;
    const REGION_BITS: i32 = 5;
    pub const REGION_SIZE: i32 = 32;
    const REGION_MASK: i32 = 31;
    pub const REGION_MAX_INDEX: i32 = 31;
    const HASH_A: i32 = 1664525;
    const HASH_C: i32 = 1013904223;
    const HASH_Z_XOR: i32 = -559038737;

    pub const fn new(x: i32, z: i32) -> Self {
        Self { x, z }
    }

    pub fn x(&self) -> i32 {
        self.x
    }

    pub fn z(&self) -> i32 {
        self.z
    }

    pub fn containing(pos: BlockPos) -> ChunkPos {
        ChunkPos::new(
            SectionPos::block_to_section_coord(pos.get_x()),
            SectionPos::block_to_section_coord(pos.get_z()),
        )
    }

    pub fn unpack(key: i64) -> ChunkPos {
        ChunkPos::new(key as i32, (key >> 32) as i32)
    }

    pub fn min_from_region(region_x: i32, region_z: i32) -> ChunkPos {
        ChunkPos::new(region_x << 5, region_z << 5)
    }

    pub fn max_from_region(region_x: i32, region_z: i32) -> ChunkPos {
        ChunkPos::new((region_x << 5) + 31, (region_z << 5) + 31)
    }

    pub fn pack(&self) -> i64 {
        Self::pack_xyz(self.x, self.z)
    }

    pub const fn pack_xyz(x: i32, z: i32) -> i64 {
        (x as i64 & Self::COORD_MASK) | ((z as i64 & Self::COORD_MASK) << 32)
    }

    pub fn from_section_node(section_node: i64) -> i64 {
        Self::pack_xyz(
            SectionPos::x_long(section_node),
            SectionPos::z_long(section_node),
        )
    }

    pub fn pack_block_pos(pos: BlockPos) -> i64 {
        Self::pack_xyz(
            SectionPos::block_to_section_coord(pos.get_x()),
            SectionPos::block_to_section_coord(pos.get_z()),
        )
    }

    pub fn get_x_long(pos: i64) -> i32 {
        (pos & Self::COORD_MASK) as i32
    }

    pub fn get_z_long(pos: i64) -> i32 {
        ((pos as u64 >> 32) & Self::COORD_MASK as u64) as i32
    }

    /// Java `hashCode()` = `hash(x, z)`.
    pub fn hash_code(&self) -> i32 {
        Self::hash(self.x, self.z)
    }

    pub fn hash(x: i32, z: i32) -> i32 {
        let x_transform = Self::HASH_A.wrapping_mul(x).wrapping_add(Self::HASH_C);
        let z_transform = Self::HASH_A
            .wrapping_mul(z ^ Self::HASH_Z_XOR)
            .wrapping_add(Self::HASH_C);
        x_transform ^ z_transform
    }

    pub fn get_middle_block_x(&self) -> i32 {
        self.get_block_x(8)
    }

    pub fn get_middle_block_z(&self) -> i32 {
        self.get_block_z(8)
    }

    pub fn get_min_block_x(&self) -> i32 {
        SectionPos::section_to_block_coord(self.x)
    }

    pub fn get_min_block_z(&self) -> i32 {
        SectionPos::section_to_block_coord(self.z)
    }

    pub fn get_max_block_x(&self) -> i32 {
        self.get_block_x(15)
    }

    pub fn get_max_block_z(&self) -> i32 {
        self.get_block_z(15)
    }

    pub fn get_region_x(&self) -> i32 {
        self.x >> 5
    }

    pub fn get_region_z(&self) -> i32 {
        self.z >> 5
    }

    pub fn get_region_x_long(pos: i64) -> i32 {
        Self::get_x_long(pos) >> 5
    }

    pub fn get_region_z_long(pos: i64) -> i32 {
        Self::get_z_long(pos) >> 5
    }

    pub fn get_region_local_x(&self) -> i32 {
        self.x & 31
    }

    pub fn get_region_local_z(&self) -> i32 {
        self.z & 31
    }

    pub fn get_block_at(&self, x: i32, y: i32, z: i32) -> BlockPos {
        BlockPos::new(self.get_block_x(x), y, self.get_block_z(z))
    }

    pub fn get_block_x(&self, offset: i32) -> i32 {
        SectionPos::section_to_block_coord_offset(self.x, offset)
    }

    pub fn get_block_z(&self, offset: i32) -> i32 {
        SectionPos::section_to_block_coord_offset(self.z, offset)
    }

    pub fn get_middle_block_position(&self, y: i32) -> BlockPos {
        BlockPos::new(self.get_middle_block_x(), y, self.get_middle_block_z())
    }

    pub fn contains(&self, pos: BlockPos) -> bool {
        pos.get_x() >= self.get_min_block_x()
            && pos.get_z() >= self.get_min_block_z()
            && pos.get_x() <= self.get_max_block_x()
            && pos.get_z() <= self.get_max_block_z()
    }

    pub fn get_world_position(&self) -> BlockPos {
        BlockPos::new(self.get_min_block_x(), 0, self.get_min_block_z())
    }

    pub fn get_chessboard_distance(&self, pos: ChunkPos) -> i32 {
        self.get_chessboard_distance_xz(pos.x, pos.z)
    }

    pub fn get_chessboard_distance_xz(&self, x: i32, z: i32) -> i32 {
        mth::chessboard_distance(x, z, self.x, self.z)
    }

    pub fn distance_squared(&self, pos: ChunkPos) -> i32 {
        self.distance_squared_xz(pos.x, pos.z)
    }

    pub fn distance_squared_long(&self, pos: i64) -> i32 {
        self.distance_squared_xz(Self::get_x_long(pos), Self::get_z_long(pos))
    }

    fn distance_squared_xz(&self, x: i32, z: i32) -> i32 {
        let delta_x = x.wrapping_sub(self.x);
        let delta_z = z.wrapping_sub(self.z);
        delta_x
            .wrapping_mul(delta_x)
            .wrapping_add(delta_z.wrapping_mul(delta_z))
    }
}

impl std::fmt::Display for ChunkPos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}, {}]", self.x, self.z)
    }
}

// Keep OG private constants referenced.
const _: i32 = ChunkPos::SAFETY_MARGIN + ChunkPos::REGION_BITS + ChunkPos::REGION_MASK;
const _: i64 = ChunkPos::COORD_BITS;
