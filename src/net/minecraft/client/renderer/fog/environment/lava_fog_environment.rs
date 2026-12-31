//! Port of
//! `net/minecraft/client/renderer/fog/environment/LavaFogEnvironment`
//! — G10, TESTED_PARTIAL. Decompiled individually
//! 2026-12-31 (research/decompiled/g10/ local only).
//!
//! Base colour COLOR = ARGB.vector3fFromRGB24(-6743808)
//! = #991900. setupFog: spectator start -8 / end
//! renderDistance*0.5; fire-resistance start 0 / end 5
//! (no effects in starter scope, recorded); otherwise
//! start 0.25 / end 1.0. skyEnd = cloudEnd =
//! environmentalEnd. Applicable when the camera fluid
//! fog type is LAVA (eye in lava; lava fog detection
//! does not use camera position, unlike water).

use crate::net::minecraft::client::renderer::fog::fog_data::FogData;

/// LavaFogEnvironment.COLOR #991900 as RGB.
pub const LAVA_FOG_COLOR: [f32; 3] = [
    0x99 as f32 / 255.0,
    0x19 as f32 / 255.0,
    0x00 as f32 / 255.0,
];
pub const LAVA_FOG_START: f32 = 0.25;
pub const LAVA_FOG_END: f32 = 1.0;
pub const LAVA_FOG_START_FIRE_RESISTANCE: f32 = 0.0;
pub const LAVA_FOG_END_FIRE_RESISTANCE: f32 = 5.0;
pub const LAVA_FOG_START_SPECTATOR: f32 = -8.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct LavaFogEnvironment;

impl LavaFogEnvironment {
    pub fn setup_fog(&self, fog: &mut FogData, spectator: bool, render_distance: f32) {
        if spectator {
            fog.environmental_start = LAVA_FOG_START_SPECTATOR;
            fog.environmental_end = render_distance * 0.5;
        } else {
            fog.environmental_start = LAVA_FOG_START;
            fog.environmental_end = LAVA_FOG_END;
        }
        fog.sky_end = fog.environmental_end;
        fog.cloud_end = fog.environmental_end;
        fog.color = [LAVA_FOG_COLOR[0], LAVA_FOG_COLOR[1], LAVA_FOG_COLOR[2], 1.0];
    }
}
