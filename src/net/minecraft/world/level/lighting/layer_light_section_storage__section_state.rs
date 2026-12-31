//! Port of `LayerLightSectionStorage$SectionState` — C4,
//! TESTED_PARTIAL. Decompiled + bytecode-checked 2026-12-30.
//! Packed byte: bit 5 (32) HAS_DATA, bits 0-4 neighbor count
//! (mask 31, range 0..=26).

use super::layer_light_section_storage__section_type::SectionType;

pub const EMPTY: i8 = 0;
const MIN_NEIGHBORS: i32 = 0;
const MAX_NEIGHBORS: i32 = 26;
const HAS_DATA_BIT: i8 = 32;
const NEIGHBOR_COUNT_BITS: i8 = 31;

pub fn has_data_set(state: i8, has_data: bool) -> i8 {
    if has_data {
        state | HAS_DATA_BIT
    } else {
        state & !HAS_DATA_BIT
    }
}

pub fn neighbor_count_set(state: i8, neighbor_count: i32) -> i8 {
    if (MIN_NEIGHBORS..=MAX_NEIGHBORS).contains(&neighbor_count) {
        (state & !NEIGHBOR_COUNT_BITS) | (neighbor_count as i8 & NEIGHBOR_COUNT_BITS)
    } else {
        panic!("IllegalArgumentException: Neighbor count was not within range [0; 26]")
    }
}

pub fn has_data(state: i8) -> bool {
    state & HAS_DATA_BIT != 0
}

pub fn neighbor_count(state: i8) -> i32 {
    (state & NEIGHBOR_COUNT_BITS) as i32
}

pub fn section_type(state: i8) -> SectionType {
    if state == 0 {
        SectionType::Empty
    } else if has_data(state) {
        SectionType::LightAndData
    } else {
        SectionType::LightOnly
    }
}
