//! Partial port of
//! `net/minecraft/client/renderer/fog/environment/AtmosphericFogEnvironment`
//! — G7, TESTED_PARTIAL (tests/g7_fog_streaming.rs).
//!
//! Decompiled individually 2026-12-31. Plains-day subset:
//! environmental start/end from EnvironmentAttributes
//! defaults (0 / 1024), skyEnd = min(renderDistanceBlocks,
//! 512), cloudEnd = min(cloudRange*16, 2048), base colour
//! = srgbLerp toward sky colour by
//! `1 - pow(clampedLerp(min(512/16, renderChunks)/32,
//! 0.25, 1), 0.25)`, with the sunrise/sunset sun-facing
//! blend when render distance >= 4 (unreachable under the
//! G7 G96 cap of 3, implemented anyway). Rain fog,
//! weather darken and boss fog are deferred (no weather
//! system yet); rainFogMultiplier stays 0.

use super::fog_environment::{
    clamped_lerp, multiply_color, srgb_lerp, CLOUD_FOG_END_DISTANCE_DEFAULT, FOG_COLOR,
    FOG_END_DISTANCE_DEFAULT, FOG_START_DISTANCE_DEFAULT, SKY_COLOR, SKY_FOG_END_DISTANCE_DEFAULT,
};
use crate::net::minecraft::client::renderer::fog::fog_data::FogData;
use crate::platform::day_cycle::DayState;

#[derive(Clone, Copy, Debug)]
pub struct AtmosphericFogEnvironment {
    pub rain_fog_multiplier: f32,
    /// G8: current-biome sky/fog attribute colours (dimension
    /// defaults when the biome has no override). OG samples
    /// environment attributes positionally with interpolation;
    /// McRust uses the camera biome (stated subset).
    pub sky_base: [f32; 3],
    pub fog_base: [f32; 3],
}

impl Default for AtmosphericFogEnvironment {
    fn default() -> Self {
        AtmosphericFogEnvironment {
            rain_fog_multiplier: 0.0,
            sky_base: SKY_COLOR,
            fog_base: FOG_COLOR,
        }
    }
}

impl AtmosphericFogEnvironment {
    pub fn new() -> Self {
        Self::default()
    }

    /// OG getBaseColor, plains-day subset. `forward` is
    /// the camera forward vector (sun-facing test).
    pub fn get_base_color(
        &self,
        render_distance_chunks: i32,
        day: &DayState,
        forward: [f32; 3],
    ) -> [f32; 3] {
        let mut fog_color = multiply_color(self.fog_base, day.fog_color_multiplier);
        if render_distance_chunks >= 4 {
            let sun_angle = day.sun_angle_deg.to_radians();
            let sun_x = if sun_angle.sin() > 0.0 { -1.0 } else { 1.0 };
            let looking = forward[0] * sun_x;
            if looking > 0.0 {
                let alpha = day.sunrise_color[0];
                if alpha > 0.0 {
                    fog_color = srgb_lerp(
                        looking * alpha,
                        fog_color,
                        [
                            day.sunrise_color[1],
                            day.sunrise_color[2],
                            day.sunrise_color[3],
                        ],
                    );
                }
            }
        }
        let sky_color = multiply_color(self.sky_base, day.sky_color_multiplier);
        let sky_fog_end_chunks =
            (SKY_FOG_END_DISTANCE_DEFAULT / 16.0).min(render_distance_chunks as f32);
        let mut mix = clamped_lerp(sky_fog_end_chunks / 32.0, 0.25, 1.0);
        mix = 1.0 - mix.powf(0.25);
        srgb_lerp(mix, fog_color, sky_color)
    }

    /// Sky colour for the clear/sky disc (dimension sky
    /// colour times the day-timeline multiplier).
    pub fn sky_color(&self, day: &DayState) -> [f32; 3] {
        multiply_color(self.sky_base, day.sky_color_multiplier)
    }

    /// OG setupFog subset. `render_distance_blocks` is
    /// effective render distance * 16.
    pub fn setup_fog(
        &self,
        fog: &mut FogData,
        render_distance_blocks: f32,
        cloud_range_chunks: i32,
    ) {
        fog.environmental_start = FOG_START_DISTANCE_DEFAULT + -160.0 * self.rain_fog_multiplier;
        let min_rain_end = 96.0f32.min(FOG_END_DISTANCE_DEFAULT);
        fog.environmental_end =
            min_rain_end.max(FOG_END_DISTANCE_DEFAULT + -256.0 * self.rain_fog_multiplier);
        fog.sky_end = render_distance_blocks.min(SKY_FOG_END_DISTANCE_DEFAULT);
        fog.cloud_end = (cloud_range_chunks as f32 * 16.0).min(CLOUD_FOG_END_DISTANCE_DEFAULT);
    }
}
