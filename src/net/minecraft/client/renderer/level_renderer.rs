//! Partial port of `net/minecraft/client/renderer/LevelRenderer`
//! — H stream (2026-12-31), TESTED_PARTIAL
//! (tests/h_render.rs).
//!
//! Decompiled individually 2026-12-31 (with
//! LevelExtractor, RenderPipelines.crumbling,
//! rendertype_crumbling.fsh, destroy_stage textures):
//! the main pass clears with the FOG colour and draws
//! sky before solid terrain (platform renderer honours
//! that order; see sky_renderer disc/occluder), the
//! camera entity is extracted for rendering (model +
//! shadow) only when the camera is detached or the
//! entity is sleeping (LevelExtractor
//! .extractVisibleEntities — so the local player's blob
//! shadow is NOT visible in first person), and block
//! destruction renders the block model with the
//! crumbling pipeline: BlendFunction DST_COLOR /
//! SRC_COLOR (multiply), depth test GREATER_EQUAL
//! (reversed-Z; LEQUAL here), no depth write, polygon
//! offset (1, 10), fragment discard alpha < 0.1. The
//! destroy_stage sprites are white with alpha 1/255
//! (discarded) and grey cracks (61 / 155) at alpha 255,
//! so multiply gives 2*61/255 and 2*155/255 darkening;
//! the old normal-alpha 0.85 draw washed the block grey
//! (Jayson shot). Starter subset: crumbling quads are
//! the full-cube faces (OG re-tesselates the block
//! model; starter blocks are full cubes).

use crate::platform::render_math::{BlendMode, DynamicQuad, DynamicVertex};

/// OG LevelExtractor camera-entity extraction gate:
/// `entity != camera.entity() || camera.isDetached() ||
/// camera entity is a sleeping LivingEntity`. For the
/// local player this is exactly "shadow/model visible
/// only detached or sleeping".
pub fn camera_entity_extracted(is_camera_entity: bool, detached: bool, sleeping: bool) -> bool {
    !is_camera_entity || detached || sleeping
}

/// Destroy stage for a break progress in [0, 1):
/// OG `(int)(progress * 10)` clamped to the 10 sprites
/// (progress >= 1 breaks the block; the clamp only
/// guards the frame where progress reaches 1 first).
pub fn destroy_stage(progress: f32) -> Option<i32> {
    if progress <= 0.0 {
        None
    } else {
        Some(((progress * 10.0) as i32).clamp(0, 9))
    }
}

/// Crumbling overlay quads for a full-cube block at
/// `pos`: coplanar faces (polygon offset, no inflate),
/// destroy_stage texture, multiply blend, alpha cutoff
/// 0.1, no depth write, fog + lightmap applied (OG
/// crumbling shader applies fog; vertex colour is the
/// quad-instance brightness — white here, the multiply
/// darkening is in the blend, not the colour).
pub fn crumbling_quads(pos: (i32, i32, i32), stage: i32, light: [f32; 2]) -> Vec<DynamicQuad> {
    if !(0..10).contains(&stage) {
        return Vec::new();
    }
    let (x0, y0, z0) = (pos.0 as f32, pos.1 as f32, pos.2 as f32);
    let (x1, y1, z1) = (x0 + 1.0, y0 + 1.0, z0 + 1.0);
    // FaceInfo vertex order per face (see
    // block_model_lighter docs): down, up, north,
    // south, west, east.
    let faces: [[[f32; 3]; 4]; 6] = [
        [[x0, y0, z1], [x0, y0, z0], [x1, y0, z0], [x1, y0, z1]],
        [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
        [[x1, y1, z0], [x1, y0, z0], [x0, y0, z0], [x0, y1, z0]],
        [[x0, y1, z1], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1]],
        [[x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1]],
        [[x1, y1, z1], [x1, y0, z1], [x1, y0, z0], [x1, y1, z0]],
    ];
    let uvs = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
    faces
        .iter()
        .map(|face| {
            let vertices = std::array::from_fn(|i| {
                DynamicVertex::new(face[i], uvs[i], [1.0, 1.0, 1.0, 1.0], light)
            });
            let mut quad = DynamicQuad::new(format!("block/destroy_stage_{stage}"), vertices);
            quad.blend = true;
            quad.blend_mode = BlendMode::Crumbling;
            quad.depth_write = false;
            quad.depth_test = true;
            quad.cull = true;
            quad.alpha_cutoff = 0.1;
            quad.polygon_offset = true;
            quad
        })
        .collect()
}

/// I2: OG Window.getAppropriateLineWidth:
/// max(2.5, width / 1920 * 2.5).
pub fn appropriate_line_width(window_width: i32) -> f32 {
    (window_width as f32 / 1920.0 * 2.5).max(2.5)
}

/// I2: OG LevelRenderer.submitBlockOutline colours:
/// normal ARGB.black(102) (alpha 102/255 = 0.4);
/// high-contrast underlay opaque black at width 7,
/// main colour -11010079 (0xFF... light blue-grey).
pub const OUTLINE_COLOR: [f32; 4] = [0.0, 0.0, 0.0, 102.0 / 255.0];
pub const OUTLINE_HIGH_CONTRAST_UNDERLAY: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
pub const OUTLINE_HIGH_CONTRAST_COLOR: [f32; 4] = [
    ((-11010079i32 >> 16) & 0xFF) as f32 / 255.0,
    ((-11010079i32 >> 8) & 0xFF) as f32 / 255.0,
    (-11010079i32 & 0xFF) as f32 / 255.0,
    1.0,
];
pub const OUTLINE_HIGH_CONTRAST_UNDERLAY_WIDTH: f32 = 7.0;

/// I2: OG ShapeOutlineFeatureRenderer equivalent for
/// the starter shape boxes: every box edge (no inflate)
/// as a camera-facing ribbon quad of `line_width_px`
/// screen pixels. OG submits GL lines with
/// VIEW_OFFSET_Z_LAYERING; GLES line width is capped at
/// 1px on many devices, so ribbons with polygon offset
/// reproduce the OG width/colour/depth behaviour:
/// depth-tested (never visible through terrain/water),
/// no depth write, translucent blend. The old outline
/// was a full cube inflated by 0.001, alpha 0.6, 1px,
/// depth test disabled — floating on grass/air and
/// visible through water.
#[allow(clippy::too_many_arguments)]
pub fn outline_quads(
    pos: (i32, i32, i32),
    boxes: &[[i32; 6]],
    camera_pos: [f32; 3],
    fov_deg: f32,
    viewport_height: i32,
    line_width_px: f32,
    color: [f32; 4],
) -> Vec<DynamicQuad> {
    let mut out = Vec::new();
    let tan_half_fov = (fov_deg.to_radians() * 0.5).tan();
    for b in boxes {
        let min = [
            pos.0 as f32 + b[0] as f32 / 16.0,
            pos.1 as f32 + b[1] as f32 / 16.0,
            pos.2 as f32 + b[2] as f32 / 16.0,
        ];
        let max = [
            pos.0 as f32 + b[3] as f32 / 16.0,
            pos.1 as f32 + b[4] as f32 / 16.0,
            pos.2 as f32 + b[5] as f32 / 16.0,
        ];
        let corners: [[f32; 3]; 8] = [
            [min[0], min[1], min[2]],
            [max[0], min[1], min[2]],
            [max[0], min[1], max[2]],
            [min[0], min[1], max[2]],
            [min[0], max[1], min[2]],
            [max[0], max[1], min[2]],
            [max[0], max[1], max[2]],
            [min[0], max[1], max[2]],
        ];
        let edges = [
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0),
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 4),
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7),
        ];
        for (a, b) in edges {
            let (p0, p1) = (corners[a], corners[b]);
            let mid = [
                (p0[0] + p1[0]) * 0.5,
                (p0[1] + p1[1]) * 0.5,
                (p0[2] + p1[2]) * 0.5,
            ];
            let view = [
                mid[0] - camera_pos[0],
                mid[1] - camera_pos[1],
                mid[2] - camera_pos[2],
            ];
            let dist = (view[0] * view[0] + view[1] * view[1] + view[2] * view[2])
                .sqrt()
                .max(0.01);
            // World half-width for line_width_px pixels.
            let half = line_width_px * dist * tan_half_fov / viewport_height.max(1) as f32;
            let edge = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            // side = normalize(edge x view) * half
            let side = [
                edge[1] * view[2] - edge[2] * view[1],
                edge[2] * view[0] - edge[0] * view[2],
                edge[0] * view[1] - edge[1] * view[0],
            ];
            let side_len = (side[0] * side[0] + side[1] * side[1] + side[2] * side[2]).sqrt();
            if side_len <= 1e-6 {
                continue;
            }
            let side = [
                side[0] / side_len * half,
                side[1] / side_len * half,
                side[2] / side_len * half,
            ];
            let verts = [
                [p0[0] - side[0], p0[1] - side[1], p0[2] - side[2]],
                [p1[0] - side[0], p1[1] - side[1], p1[2] - side[2]],
                [p1[0] + side[0], p1[1] + side[1], p1[2] + side[2]],
                [p0[0] + side[0], p0[1] + side[1], p0[2] + side[2]],
            ];
            let vertices = std::array::from_fn(|i| {
                DynamicVertex::new(verts[i], [0.0, 0.0], color, [0.0, 0.0])
            });
            let mut quad = DynamicQuad::new("", vertices);
            quad.blend = true;
            quad.blend_mode = BlendMode::Translucent;
            quad.depth_test = true;
            quad.depth_write = false;
            quad.cull = false;
            quad.polygon_offset = true;
            quad.apply_fog = false;
            quad.apply_lightmap = false;
            out.push(quad);
        }
    }
    out
}
