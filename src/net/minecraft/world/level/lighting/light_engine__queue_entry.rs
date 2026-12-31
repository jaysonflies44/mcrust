//! Port of `net/minecraft/world/level/lighting/LightEngine$QueueEntry`
//! — C4, TESTED_PARTIAL. Decompiled + bytecode-checked 2026-12-30.
//!
//! Packed long: bits 0-3 from-level (LEVEL_MASK 15), bits 4-9
//! direction mask (DIRECTIONS_MASK 1008 = 0b1111110000, bit
//! ordinal+4 per Direction), bit 10 FLAG_FROM_EMPTY_SHAPE (1024),
//! bit 11 FLAG_INCREASE_FROM_EMISSION (2048).

use crate::net::minecraft::core::direction::Direction;

const FROM_LEVEL_BITS: i32 = 4;
const DIRECTION_BITS: i32 = 6;
const LEVEL_MASK: i64 = 15;
const DIRECTIONS_MASK: i64 = 1008;
const FLAG_FROM_EMPTY_SHAPE: i64 = 1024;
const FLAG_INCREASE_FROM_EMISSION: i64 = 2048;

const _: i32 = FROM_LEVEL_BITS + DIRECTION_BITS;

pub fn decrease_skip_one_direction(old_from_level: i32, skip_direction: Direction) -> i64 {
    with_level(
        without_direction(DIRECTIONS_MASK, skip_direction),
        old_from_level,
    )
}

pub fn decrease_all_directions(old_from_level: i32) -> i64 {
    with_level(DIRECTIONS_MASK, old_from_level)
}

pub fn increase_light_from_emission(new_from_level: i32, from_empty_shape: bool) -> i64 {
    let mut increase_data = DIRECTIONS_MASK | FLAG_INCREASE_FROM_EMISSION;
    if from_empty_shape {
        increase_data |= FLAG_FROM_EMPTY_SHAPE;
    }
    with_level(increase_data, new_from_level)
}

pub fn increase_skip_one_direction(
    new_from_level: i32,
    from_empty_shape: bool,
    skip_direction: Direction,
) -> i64 {
    let mut increase_data = without_direction(DIRECTIONS_MASK, skip_direction);
    if from_empty_shape {
        increase_data |= FLAG_FROM_EMPTY_SHAPE;
    }
    with_level(increase_data, new_from_level)
}

pub fn increase_only_one_direction(
    new_from_level: i32,
    from_empty_shape: bool,
    direction: Direction,
) -> i64 {
    let mut increase_data = 0i64;
    if from_empty_shape {
        increase_data |= FLAG_FROM_EMPTY_SHAPE;
    }
    increase_data = with_direction(increase_data, direction);
    with_level(increase_data, new_from_level)
}

pub fn increase_sky_source_in_directions(
    down: bool,
    north: bool,
    south: bool,
    west: bool,
    east: bool,
) -> i64 {
    let mut increase_data = with_level(0, 15);
    if down {
        increase_data = with_direction(increase_data, Direction::Down);
    }
    if north {
        increase_data = with_direction(increase_data, Direction::North);
    }
    if south {
        increase_data = with_direction(increase_data, Direction::South);
    }
    if west {
        increase_data = with_direction(increase_data, Direction::West);
    }
    if east {
        increase_data = with_direction(increase_data, Direction::East);
    }
    increase_data
}

pub fn get_from_level(entry: i64) -> i32 {
    (entry & LEVEL_MASK) as i32
}

pub fn is_from_empty_shape(entry: i64) -> bool {
    entry & FLAG_FROM_EMPTY_SHAPE != 0
}

pub fn is_increase_from_emission(entry: i64) -> bool {
    entry & FLAG_INCREASE_FROM_EMISSION != 0
}

pub fn should_propagate_in_direction(entry: i64, direction: Direction) -> bool {
    entry & (1i64 << (direction.ordinal() as i64 + 4)) != 0
}

fn with_level(entry: i64, level: i32) -> i64 {
    entry & !LEVEL_MASK | (level as i64 & LEVEL_MASK)
}

fn with_direction(entry: i64, direction: Direction) -> i64 {
    entry | (1i64 << (direction.ordinal() as i64 + 4))
}

fn without_direction(entry: i64, direction: Direction) -> i64 {
    entry & !(1i64 << (direction.ordinal() as i64 + 4))
}
