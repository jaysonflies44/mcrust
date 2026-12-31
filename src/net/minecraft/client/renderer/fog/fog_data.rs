//! Partial port of
//! `net/minecraft/client/renderer/fog/FogData` — G7,
//! TESTED_PARTIAL (tests/g7_fog_streaming.rs).
//! Field-for-field mirror of the decompiled class
//! (2026-12-31); `color` is RGBA.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogData {
    pub environmental_start: f32,
    pub render_distance_start: f32,
    pub environmental_end: f32,
    pub render_distance_end: f32,
    pub sky_end: f32,
    pub cloud_end: f32,
    pub should_create_boss_fog: bool,
    pub color: [f32; 4],
}

impl Default for FogData {
    fn default() -> Self {
        Self {
            environmental_start: 0.0,
            render_distance_start: 0.0,
            environmental_end: 0.0,
            render_distance_end: 0.0,
            sky_end: 0.0,
            cloud_end: 0.0,
            should_create_boss_fog: false,
            color: [0.0; 4],
        }
    }
}
