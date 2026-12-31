//! Port of `net/minecraft/world/level/LevelReader` — C4 subset,
//! TESTED_PARTIAL (brightness defaults only). Decompiled +
//! bytecode-checked 2026-12-30: getMaxLocalRawBrightness bounds
//! +/-30000000 else 15; getEffectiveSkyBrightness =
//! max(sky - skyDarken, 0).

use super::block_and_light_getter;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::world::level::light_layer::LightLayer;
use crate::net::minecraft::world::level::lighting::level_light_engine::LevelLightEngine;

pub fn get_max_local_raw_brightness(
    engine: &LevelLightEngine,
    pos: BlockPos,
    sky_darkening: i32,
) -> i32 {
    if pos.get_x() >= -30000000
        && pos.get_z() >= -30000000
        && pos.get_x() < 30000000
        && pos.get_z() < 30000000
    {
        block_and_light_getter::get_raw_brightness(engine, pos, sky_darkening)
    } else {
        15
    }
}

pub fn get_effective_sky_brightness(
    engine: &LevelLightEngine,
    pos: BlockPos,
    sky_darken: i32,
) -> i32 {
    (block_and_light_getter::get_brightness(engine, LightLayer::Sky, pos) - sky_darken).max(0)
}
