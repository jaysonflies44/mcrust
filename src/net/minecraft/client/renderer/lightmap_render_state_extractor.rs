//! Partial port of
//! `net/minecraft/client/renderer/LightmapRenderStateExtractor`
//! plus the `shaders/core/lightmap.fsh` colour math — G7,
//! TESTED_PARTIAL (tests/g7_lighting.rs).
//!
//! Decompiled/read from the 26.4.1 JAR 2026-12-31.
//! Extractor subset: blockFactor = flicker + 1.4 (flicker
//! random walk `(r-r)*r*r*0.1`, decay 0.9 per tick, using
//! the ported RandomSource), block tint default #ffd88c,
//! sky factor/colour from the day timeline, ambient
//! #0a0a0a (overworld dimension_type), brightness =
//! max(0, gamma) (darkness effect deferred), night
//! vision / boss darkening deferred at 0.
//!
//! `lightmap_color` is the exact lightmap.fsh host twin:
//! level = floor(coord*16)/15 after sample_lightmap's
//! clamp(coord + 0.5/16, 0.5/16, 15.5/16);
//! get_brightness(l) = l/(4-3l); colour =
//! max(ambient, nightVision*intensity) +
//! skyColor*get_brightness(sky)*skyFactor +
//! mix(blockTint, white, 0.9*(2*block-1)^2) *
//! get_brightness(block)*blockFactor, then boss/darkness
//! scale, clamp, notGamma mix by brightness.

use super::state::lightmap_render_state::LightmapRenderState;
use crate::net::minecraft::client::renderer::block::block_model_lighter::apply_brightness;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::platform::day_cycle::DayState;

pub const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
/// EnvironmentAttributes BLOCK_LIGHT_TINT default #ffd88c.
pub const BLOCK_LIGHT_TINT: [f32; 3] = [
    0xFF as f32 / 255.0,
    0xD8 as f32 / 255.0,
    0x8C as f32 / 255.0,
];
/// Overworld dimension_type ambient_light_color #0a0a0a.
pub const AMBIENT_COLOR: [f32; 3] = [10.0 / 255.0, 10.0 / 255.0, 10.0 / 255.0];
/// EnvironmentAttributes NIGHT_VISION_COLOR default #999999.
pub const NIGHT_VISION_COLOR: [f32; 3] = [0.6, 0.6, 0.6];

pub struct LightmapRenderStateExtractor {
    needs_update: bool,
    random_source: Box<dyn RandomSource>,
    block_light_flicker: f32,
}

// SAFETY: the extractor is only ever accessed under the
// Android GAME mutex (single game thread); the boxed
// RandomSource is never shared concurrently.
unsafe impl Send for LightmapRenderStateExtractor {}

impl Default for LightmapRenderStateExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl LightmapRenderStateExtractor {
    pub fn new() -> Self {
        Self {
            needs_update: true,
            random_source: crate::net::minecraft::util::random_source::create(),
            block_light_flicker: 0.0,
        }
    }

    pub fn tick(&mut self) {
        let r = &mut self.random_source;
        self.block_light_flicker +=
            (r.next_float() - r.next_float()) * r.next_float() * r.next_float() * 0.1;
        self.block_light_flicker *= 0.9;
        self.needs_update = true;
    }

    pub fn extract(&mut self, state: &mut LightmapRenderState, day: &DayState, gamma: f32) {
        state.needs_update = self.needs_update;
        if self.needs_update {
            state.block_factor = self.block_light_flicker + 1.4;
            state.block_light_tint = BLOCK_LIGHT_TINT;
            state.sky_factor = day.sky_light_factor;
            state.sky_light_color = day.sky_light_color_multiplier;
            state.ambient_color = AMBIENT_COLOR;
            state.brightness = gamma.max(0.0);
            state.darkness_effect_scale = 0.0;
            state.night_vision_effect_intensity = 0.0;
            state.night_vision_color = NIGHT_VISION_COLOR;
            state.boss_overlay_world_darkening = 0.0;
            self.needs_update = false;
        }
    }
}

/// lightmap.fsh `get_brightness`.
pub fn get_brightness(level: f32) -> f32 {
    level / (4.0 - 3.0 * level)
}

/// sample_lightmap.glsl clamp + lightmap.fsh level decode
/// for one UV2 coordinate.
pub fn decode_level(coord: f32) -> f32 {
    let clamped = (coord + 0.5 / 16.0).clamp(0.5 / 16.0, 15.5 / 16.0);
    (clamped * 16.0).floor() / 15.0
}

/// Exact lightmap.fsh colour for UV2 coords [block, sky].
pub fn lightmap_color(state: &LightmapRenderState, light: [f32; 2]) -> [f32; 3] {
    let block_level = decode_level(light[0]);
    let sky_level = decode_level(light[1]);
    let block_brightness = get_brightness(block_level) * state.block_factor;
    let sky_brightness = get_brightness(sky_level) * state.sky_factor;
    let mut color = [0.0f32; 3];
    for i in 0..3 {
        color[i] = state.ambient_color[i]
            .max(state.night_vision_color[i] * state.night_vision_effect_intensity);
        color[i] += state.sky_light_color[i] * sky_brightness;
    }
    let parabolic = (2.0 * block_level - 1.0).powi(2);
    let mix_factor = 0.9 * parabolic;
    for i in 0..3 {
        let block_color =
            state.block_light_tint[i] + (1.0 - state.block_light_tint[i]) * mix_factor;
        color[i] += block_color * block_brightness;
    }
    let scale = (1.0 - state.boss_overlay_world_darkening) * (1.0 - state.darkness_effect_scale);
    for c in &mut color {
        *c = (*c * scale).clamp(0.0, 1.0);
    }
    apply_brightness(color, state.brightness)
}
