//! Partial port of
//! `net/minecraft/client/renderer/fog/environment/FogEnvironment`
//! — G7, TESTED_PARTIAL. Decompiled 2026-12-31: the base
//! class carries the void-darkness / darken modifiers;
//! G7 implements the plains-day atmospheric subset and
//! states the rest deferred (water G9 and lava G10 fog
//! environments ported separately; blindness/darkness/
//! boss/night-vision modifiers deferred).

/// EnvironmentAttributes defaults traced from bytecode
/// (2026-12-31): fog start 0, fog end 1024, sky fog end
/// 512, cloud fog end 2048.
pub const FOG_START_DISTANCE_DEFAULT: f32 = 0.0;
pub const FOG_END_DISTANCE_DEFAULT: f32 = 1024.0;
pub const SKY_FOG_END_DISTANCE_DEFAULT: f32 = 512.0;
pub const CLOUD_FOG_END_DISTANCE_DEFAULT: f32 = 2048.0;

/// Overworld dimension_type + plains biome colours from
/// JAR JSON (tools/evidence_g7.py): sky #78a7ff,
/// fog #c0d8ff.
pub const SKY_COLOR: [f32; 3] = [0x78 as f32 / 255.0, 0xA7 as f32 / 255.0, 1.0];
pub const FOG_COLOR: [f32; 3] = [0xC0 as f32 / 255.0, 0xD8 as f32 / 255.0, 1.0];

pub fn multiply_color(base: [f32; 3], multiplier: [f32; 3]) -> [f32; 3] {
    [
        base[0] * multiplier[0],
        base[1] * multiplier[1],
        base[2] * multiplier[2],
    ]
}

/// ARGB.srgbLerp for Vector3fc: plain component lerp.
pub fn srgb_lerp(factor: f32, from: [f32; 3], to: [f32; 3]) -> [f32; 3] {
    [
        from[0] + (to[0] - from[0]) * factor,
        from[1] + (to[1] - from[1]) * factor,
        from[2] + (to[2] - from[2]) * factor,
    ]
}

pub fn clamped_lerp(factor: f32, from: f32, to: f32) -> f32 {
    from + (to - from) * factor.clamp(0.0, 1.0)
}
