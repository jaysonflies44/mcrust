//! Partial port of
//! `net/minecraft/client/renderer/block/FluidRenderer`
//! (the LiquidBlockRenderer of older versions) — H
//! stream (2026-12-31), TESTED_PARTIAL
//! (tests/h_render.rs).
//!
//! Decompiled individually 2026-12-31. The section
//! compiler's fluid meshing (existing adaptation) calls
//! these exact pieces: top-face still/flow UVs from the
//! flow vector, side-face UV window, cardinal
//! brightness, and the -0.001 top height offset. The
//! flow sprite is 32x32 and the top UV window is the
//! centre half (0.5 +- 0.25 rotated), the side window
//! is u 0..0.5, v (1-height)*0.5..0.5 — with the atlas
//! layer at native 32x32 (platform renderer) those
//! windows sample 16 texels, not 8.

/// OG top-face UVs in baked vertex order
/// (NW, SW, SE, NE). Still: full sprite. Flowing:
/// angle = atan2(flow.z, flow.x) - PI/2,
/// s = sin(angle)*0.25, c = cos(angle)*0.25, corners
/// 0.5+(-c-s,-c+s), 0.5+(-c+s,c+s), 0.5+(c+s,c-s),
/// 0.5+(c-s,-c-s).
pub fn top_uvs(flow_x: f64, flow_z: f64) -> [[f32; 2]; 4] {
    if flow_x == 0.0 && flow_z == 0.0 {
        return [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
    }
    let angle = (flow_z.atan2(flow_x) - std::f64::consts::FRAC_PI_2) as f32;
    let s = angle.sin() * 0.25;
    let c = angle.cos() * 0.25;
    [
        [0.5 + (-c - s), 0.5 + (-c + s)],
        [0.5 + (-c + s), 0.5 + (c + s)],
        [0.5 + (c + s), 0.5 + (c - s)],
        [0.5 + (c - s), 0.5 + (-c - s)],
    ]
}

pub fn is_still(flow_x: f64, flow_z: f64) -> bool {
    flow_x == 0.0 && flow_z == 0.0
}

/// OG side-face UVs in baked vertex order
/// (top-a, top-b, bottom-b, bottom-a) where a/b are the
/// face's first/second corner in FluidRenderer's
/// per-direction table: u0 = 0, u1 = 0.5,
/// v_top = (1 - height) * 0.5, v_bottom = 0.5.
pub fn side_uvs(height_a: f32, height_b: f32) -> [[f32; 2]; 4] {
    [
        [0.0, (1.0 - height_a) * 0.5],
        [0.5, (1.0 - height_b) * 0.5],
        [0.5, 0.5],
        [0.0, 0.5],
    ]
}

/// OG side brightness: cardinalLighting.up() *
/// (axis Z ? north : west) with DEFAULT cardinal
/// lighting up 1, north/south 0.8, west/east 0.6.
pub fn side_brightness(axis_z: bool) -> f32 {
    if axis_z {
        0.8
    } else {
        0.6
    }
}

/// OG MAX_FLUID_HEIGHT and the top-face height offset
/// (heights -= 0.001 before the top quad).
pub const MAX_FLUID_HEIGHT: f32 = 0.8888889;
pub const TOP_HEIGHT_OFFSET: f32 = 0.001;
