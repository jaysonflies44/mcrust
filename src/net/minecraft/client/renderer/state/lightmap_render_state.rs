//! Partial port of
//! `net/minecraft/client/renderer/state/LightmapRenderState`
//! — G7, TESTED_PARTIAL. Field mirror of the decompiled
//! class (2026-12-31).

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightmapRenderState {
    pub needs_update: bool,
    pub block_factor: f32,
    pub block_light_tint: [f32; 3],
    pub sky_factor: f32,
    pub sky_light_color: [f32; 3],
    pub ambient_color: [f32; 3],
    pub brightness: f32,
    pub darkness_effect_scale: f32,
    pub night_vision_effect_intensity: f32,
    pub night_vision_color: [f32; 3],
    pub boss_overlay_world_darkening: f32,
}

impl Default for LightmapRenderState {
    fn default() -> Self {
        Self {
            needs_update: false,
            block_factor: 0.0,
            block_light_tint: [1.0; 3],
            sky_factor: 0.0,
            sky_light_color: [1.0; 3],
            ambient_color: [1.0; 3],
            brightness: 0.0,
            darkness_effect_scale: 0.0,
            night_vision_effect_intensity: 0.0,
            night_vision_color: [1.0; 3],
            boss_overlay_world_darkening: 0.0,
        }
    }
}
