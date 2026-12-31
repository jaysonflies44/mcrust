//! Port of
//! `net/minecraft/client/renderer/fog/environment/WaterFogEnvironment`
//! — G9, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! environmentalStart = water_fog_start_distance (default
//! -8), environmentalEnd = water_fog_end_distance (default
//! 96, biome multiply modifier e.g. swamp 0.85) *
//! max(0.25, waterVision); skyEnd = cloudEnd =
//! environmentalEnd; base colour = water_fog_color
//! (default 0x050533, biome overrides parsed from JAR
//! biome JSON attributes).

use crate::net::minecraft::client::renderer::fog::fog_data::FogData;

pub const WATER_FOG_START_DEFAULT: f32 = -8.0;
pub const WATER_FOG_END_DEFAULT: f32 = 96.0;
/// Default water_fog_color 0x050533 as RGB.
pub const WATER_FOG_COLOR_DEFAULT: [f32; 3] = [
    0x05 as f32 / 255.0,
    0x05 as f32 / 255.0,
    0x33 as f32 / 255.0,
];

#[derive(Clone, Copy, Debug)]
pub struct WaterFogEnvironment {
    pub base_color: [f32; 3],
    pub end_multiplier: f32,
}

impl Default for WaterFogEnvironment {
    fn default() -> Self {
        Self {
            base_color: WATER_FOG_COLOR_DEFAULT,
            end_multiplier: 1.0,
        }
    }
}

impl WaterFogEnvironment {
    pub fn setup_fog(&self, fog: &mut FogData, water_vision: f32) {
        fog.environmental_start = WATER_FOG_START_DEFAULT;
        fog.environmental_end =
            WATER_FOG_END_DEFAULT * self.end_multiplier * water_vision.max(0.25);
        fog.sky_end = fog.environmental_end;
        fog.cloud_end = fog.environmental_end;
        fog.color = [
            self.base_color[0],
            self.base_color[1],
            self.base_color[2],
            1.0,
        ];
    }
}
