//! Port of `net/minecraft/core/QuartPos` — C3b, TESTED_PARTIAL.
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30. Quart = 4-block coordinate unit (biome/noise
//! sampling grid).

pub struct QuartPos;

impl QuartPos {
    pub const BITS: i32 = 2;
    pub const SIZE: i32 = 4;
    pub const MASK: i32 = 3;

    pub fn from_block(block_coord: i32) -> i32 {
        block_coord >> 2
    }

    pub fn quart_local(block_coord: i32) -> i32 {
        block_coord & 3
    }

    pub fn to_block(quart: i32) -> i32 {
        quart << 2
    }

    pub fn from_section(section: i32) -> i32 {
        section << 2
    }

    pub fn to_section(quart: i32) -> i32 {
        quart >> 2
    }
}
