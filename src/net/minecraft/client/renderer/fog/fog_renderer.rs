//! Partial port of
//! `net/minecraft/client/renderer/fog/FogRenderer` plus
//! the `shaders/include/fog.glsl` + `terrain.fsh` fog
//! math — G7, TESTED_PARTIAL (tests/g7_fog_streaming.rs).
//!
//! Decompiled/read from the 26.4.1 JAR 2026-12-31:
//! renderDistanceInBlocks = chunks * 16;
//! span = clamp(blocks / 10, 4, 64);
//! renderDistanceStart = blocks - span;
//! renderDistanceEnd = blocks. Shader: environmental fog
//! uses spherical distance `length(pos)`, render-distance
//! fog uses cylindrical distance
//! `max(length(pos.xz), abs(pos.y))`, total is the max of
//! the two linear values, colour mixes toward fog colour
//! by `fogValue * fogColor.a` (alpha unchanged). The
//! improved-fog sky/cloud background sampling path is
//! deferred (option stays present-but-disabled); the
//! non-improved path below is exact.

use super::environment::atmospheric_fog_environment::AtmosphericFogEnvironment;
use super::fog_data::FogData;
use crate::platform::day_cycle::DayState;

#[derive(Clone, Debug, Default)]
pub struct FogRenderer {
    pub atmospheric: AtmosphericFogEnvironment,
}

impl FogRenderer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Compute the full FogData for the atmospheric
    /// environment (plains day subset).
    pub fn compute_fog(
        &self,
        render_distance_chunks: i32,
        cloud_range_chunks: i32,
        day: &DayState,
        forward: [f32; 3],
    ) -> FogData {
        let blocks = render_distance_chunks as f32 * 16.0;
        let span = (blocks / 10.0).clamp(4.0, 64.0);
        let mut fog = FogData {
            render_distance_start: blocks - span,
            render_distance_end: blocks,
            ..FogData::default()
        };
        self.atmospheric
            .setup_fog(&mut fog, blocks, cloud_range_chunks);
        let color = self
            .atmospheric
            .get_base_color(render_distance_chunks, day, forward);
        fog.color = [color[0], color[1], color[2], 1.0];
        fog
    }
}

/// fog.glsl `linear_fog_value`.
pub fn linear_fog_value(distance: f32, start: f32, end: f32) -> f32 {
    if distance <= start {
        0.0
    } else if distance >= end {
        1.0
    } else {
        (distance - start) / (end - start)
    }
}

/// fog.glsl spherical distance.
pub fn spherical_distance(pos: [f32; 3]) -> f32 {
    (pos[0] * pos[0] + pos[1] * pos[1] + pos[2] * pos[2]).sqrt()
}

/// fog.glsl cylindrical distance.
pub fn cylindrical_distance(pos: [f32; 3]) -> f32 {
    (pos[0] * pos[0] + pos[2] * pos[2]).sqrt().max(pos[1].abs())
}

/// fog.glsl `total_fog_value` for camera-relative `pos`.
pub fn total_fog_value(fog: &FogData, pos: [f32; 3]) -> f32 {
    let environmental = linear_fog_value(
        spherical_distance(pos),
        fog.environmental_start,
        fog.environmental_end,
    );
    let render = linear_fog_value(
        cylindrical_distance(pos),
        fog.render_distance_start,
        fog.render_distance_end,
    );
    environmental.max(render)
}

/// fog.glsl `apply_fog` (non-improved path): mix RGB
/// toward fog colour by fogValue * fogColor.a.
pub fn apply_fog(color: [f32; 4], fog: &FogData, pos: [f32; 3]) -> [f32; 4] {
    let value = total_fog_value(fog, pos) * fog.color[3];
    [
        color[0] + (fog.color[0] - color[0]) * value,
        color[1] + (fog.color[1] - color[1]) * value,
        color[2] + (fog.color[2] - color[2]) * value,
        color[3],
    ]
}
