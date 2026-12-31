//! Port of `SpatialLongSet$InternalMap` key packing — C4,
//! TESTED_PARTIAL. Decompiled + bytecode-checked 2026-12-30.
//! X_BITS = log2(60000000) = 25, Z_BITS = 25, Y_BITS = 14,
//! Y_OFFSET 0, Z_OFFSET 14, X_OFFSET 39,
//! OUTER_MASK = 3<<39 | 3 | 3<<14 (low 2 bits of each axis are
//! the inner 4x4x4 cell). getOuterKey/getInnerKey/getFullKey are
//! exact; the fastutil linked-hash internals are represented by
//! insertion-ordered (outerKey, bitmask) entries in
//! spatial_long_set.rs (observable add/rem/removeFirst order
//! preserved; rehash guard $1 = never shrink below minSize).

use crate::net::minecraft::util::mth;

pub fn x_bits() -> i32 {
    mth::log2(60000000)
}
pub fn z_bits() -> i32 {
    mth::log2(60000000)
}
pub fn y_bits() -> i32 {
    64 - x_bits() - z_bits()
}

const Y_OFFSET: i32 = 0;
fn z_offset() -> i32 {
    y_bits()
}
fn x_offset() -> i32 {
    y_bits() + z_bits()
}
fn outer_mask() -> i64 {
    3i64 << x_offset() | 3 | 3i64 << z_offset()
}

pub fn get_outer_key(key: i64) -> i64 {
    key & !outer_mask()
}

pub fn get_inner_key(key: i64) -> i32 {
    let inner_x = (key >> x_offset() & 3) as i32;
    let inner_y = (key >> Y_OFFSET & 3) as i32;
    let inner_z = (key >> z_offset() & 3) as i32;
    inner_x << 4 | inner_z << 2 | inner_y
}

pub fn get_full_key(outer_key: i64, inner_key: i32) -> i64 {
    let mut outer_key = outer_key;
    outer_key |= ((inner_key >> 4 & 3) as i64) << x_offset();
    outer_key |= ((inner_key >> 2 & 3) as i64) << z_offset();
    outer_key | ((inner_key & 3) as i64) << Y_OFFSET
}
