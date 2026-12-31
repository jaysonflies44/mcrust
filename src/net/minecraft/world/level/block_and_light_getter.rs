//! Port of `net/minecraft/world/level/BlockAndLightGetter` — C4
//! subset, TESTED_PARTIAL. Decompiled + bytecode-checked
//! 2026-12-30: getBrightness(layer,pos) via layer listener,
//! getRawBrightness(pos,darkening) via engine, canSeeSky =
//! sky brightness >= 15.

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::world::level::light_layer::LightLayer;
use crate::net::minecraft::world::level::lighting::level_light_engine::LevelLightEngine;

pub fn get_brightness(engine: &LevelLightEngine, layer: LightLayer, pos: BlockPos) -> i32 {
    engine.get_layer_listener(layer).get_light_value(pos)
}

pub fn get_raw_brightness(engine: &LevelLightEngine, pos: BlockPos, darkening: i32) -> i32 {
    engine.get_raw_brightness(pos, darkening)
}

pub fn can_see_sky(engine: &LevelLightEngine, pos: BlockPos) -> bool {
    get_brightness(engine, LightLayer::Sky, pos) >= 15
}
