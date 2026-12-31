//! Partial port of
//! `net/minecraft/client/renderer/block/BlockModelLighter` — C5
//! flat core + G7 smooth/AO cubic path, TESTED_PARTIAL
//! (tests/c5_meshing.rs, tests/g7_lighting.rs).
//!
//! OG BlockModelLighter (decompiled individually 2026-12-30,
//! 736 lines) computes per-vertex brightness + light coords for
//! baked quads, including smooth lighting / ambient occlusion
//! (the `smooth` path with its per-corner light blending) and a
//! flat path. This C5 subset ports only the flat-lighting core
//! the section mesher needs, as three pure functions:
//!
//! * `directional_brightness` — CardinalLighting.DEFAULT.byFace,
//!   the per-face shade factor OG applies to a quad by its facing
//!   (BlockModelLighter's shade lookup; dimension cardinal
//!   lighting selection is deferred, DEFAULT is the overworld).
//! * `light_brightness` — the lightmap brightness curve. OG
//!   applies it in the lightmap shader
//!   (assets/minecraft/shaders/core/lightmap.fsh,
//!   `get_brightness(float level) { float curvedLevel = level /
//!   (4.0 - 3.0 * level); ... }` with level = lightLevel / 15).
//!   The mesher bakes this curve into vertex colours instead of
//!   sampling a lightmap texture (documented adaptation: same
//!   curve, evaluated per face on the CPU; the shader-side
//!   night-vision / darkness / sky-factor terms of lightmap.fsh
//!   are deferred).
//! * `face_light` — directional * max(sky curve, block curve).
//!   OG keeps sky and block light as separate lightmap
//!   coordinates and combines them in the shader; taking the max
//!   of the two curved values is the flat subset's documented
//!   approximation of that combination at full daylight /
//!   block-light dominance. G7 adds the exact cubic-face
//!   smooth path (`prepare_quad_ambient_occlusion`):
//!   adjacency corners, diagonal light-permeable fallback
//!   (including the shade0/light0 quirk for pairs not
//!   involving corner 0), centre light/shade rules,
//!   per-vertex shade averages, LightCoordsUtil.smoothBlend
//!   and AmbientVertexRemap, then directional scaling.
//!   The partial-face weighted path is deferred (starter
//!   faces are full-cube; stated in KNOWN_DIFFERENCES).

use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::util::light_coords_util;
use crate::net::minecraft::world::level::cardinal_lighting::CardinalLighting;

/// Per-face shade factor: `CardinalLighting.DEFAULT.byFace`.
pub fn directional_brightness(direction: Direction) -> f32 {
    CardinalLighting::DEFAULT.by_face(direction)
}

/// Lightmap brightness curve for a light level in 0..=15
/// (clamped): with `l = level / 15`, returns `l / (4 - 3l)`
/// (lightmap.fsh `get_brightness`). Level 15 -> 1.0,
/// level 0 -> 0.0.
pub fn light_brightness(level: i32) -> f32 {
    let l = level.clamp(0, 15) as f32 / 15.0;
    l / (4.0 - 3.0 * l)
}

/// Flat per-face light multiplier: directional shade times the
/// brighter of the curved sky / block light levels. See module
/// docs for what this approximates and what is deferred (AO).
pub fn face_light(sky: i32, block: i32, direction: Direction) -> f32 {
    directional_brightness(direction) * light_brightness(sky).max(light_brightness(block))
}

/// OG lightmap.fsh notGamma + BrightnessFactor mix (G2
/// gamma option). OG applies it to the lightmap colour
/// before texture multiply; McRust applies the same curve
/// in the world shader to baked light colour (stated
/// approximation: directional shade is inside the baked
/// colour). This host twin pins the exact formula.
pub fn apply_brightness(color: [f32; 3], gamma: f32) -> [f32; 3] {
    let clamped = [
        color[0].clamp(0.0, 1.0),
        color[1].clamp(0.0, 1.0),
        color[2].clamp(0.0, 1.0),
    ];
    let max_component = clamped[0].max(clamped[1]).max(clamped[2]);
    if max_component <= 0.0 {
        return clamped;
    }
    let max_inverted = 1.0 - max_component;
    let max_scaled = 1.0 - max_inverted.powi(4);
    let factor = max_scaled / max_component;
    let gamma = gamma.clamp(0.0, 1.0);
    [
        clamped[0] + (clamped[0] * factor - clamped[0]) * gamma,
        clamped[1] + (clamped[1] * factor - clamped[1]) * gamma,
        clamped[2] + (clamped[2] * factor - clamped[2]) * gamma,
    ]
}

/// World sampling the smooth path needs (OG
/// BlockAndTintGetter + BlockState queries, starter form).
pub trait LightSampler {
    /// Packed light coords at a position, including the
    /// state's own emission (LightCoordsUtil.getLightCoords).
    fn light_coords(&self, pos: [i32; 3]) -> i32;
    /// BlockState.getShadeBrightness: 0.2 for a full
    /// collision cube, else 1.0 (TransparentBlock: 1.0).
    fn shade_brightness(&self, pos: [i32; 3]) -> f32;
    /// BlockState.isLightPermeable.
    fn light_permeable(&self, pos: [i32; 3]) -> bool;
    /// BlockState.isSolidRender.
    fn solid_render(&self, pos: [i32; 3]) -> bool;
}

/// Per-vertex result in OG baked-quad vertex order
/// (AmbientVertexRemap already applied). Brightness is
/// AO shade level * directional brightness; light coords
/// are smooth packed bytes (block low, sky << 16).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuadLighting {
    pub brightness: [f32; 4],
    pub light_coords: [i32; 4],
}

pub fn adjacency_corners(direction: Direction) -> [Direction; 4] {
    use Direction::*;
    match direction {
        Down => [West, East, North, South],
        Up => [East, West, North, South],
        North => [Up, Down, East, West],
        South => [West, East, Down, Up],
        West => [Up, Down, North, South],
        East => [Down, Up, North, South],
    }
}

pub fn ambient_vertex_remap(direction: Direction) -> [usize; 4] {
    match direction {
        Direction::Down => [0, 1, 2, 3],
        Direction::Up => [2, 3, 0, 1],
        Direction::North => [3, 0, 1, 2],
        Direction::South => [0, 1, 2, 3],
        Direction::West => [3, 0, 1, 2],
        Direction::East => [1, 2, 3, 0],
    }
}

fn offset(pos: [i32; 3], direction: Direction) -> [i32; 3] {
    [
        pos[0] + direction.get_step_x(),
        pos[1] + direction.get_step_y(),
        pos[2] + direction.get_step_z(),
    ]
}

/// OG prepareQuadAmbientOcclusion, cubic/non-partial
/// branch. `shade_direction` is the directional-brightness
/// face (shade_direction_override or the quad direction).
pub fn prepare_quad_ambient_occlusion(
    sampler: &dyn LightSampler,
    center: [i32; 3],
    direction: Direction,
    face_cubic: bool,
    shade_direction: Direction,
) -> QuadLighting {
    let base = if face_cubic {
        offset(center, direction)
    } else {
        center
    };
    let corners = adjacency_corners(direction);
    let mut light = [0i32; 4];
    let mut shade = [0.0f32; 4];
    for i in 0..4 {
        let pos = offset(base, corners[i]);
        light[i] = sampler.light_coords(pos);
        shade[i] = sampler.shade_brightness(pos);
    }
    let mut permeable = [false; 4];
    for i in 0..4 {
        permeable[i] = sampler.light_permeable(offset(offset(base, corners[i]), direction));
    }
    // Diagonal corners; OG fallback reuses shade0/light0
    // for every pair (preserved quirk).
    let diagonal = |a: usize, b: usize| -> (f32, i32) {
        if !permeable[b] && !permeable[a] {
            (shade[0], light[0])
        } else {
            let pos = offset(offset(base, corners[a]), corners[b]);
            (sampler.shade_brightness(pos), sampler.light_coords(pos))
        }
    };
    let (shade_corner02, light_corner02) = diagonal(0, 2);
    let (shade_corner03, light_corner03) = diagonal(0, 3);
    let (shade_corner12, light_corner12) = diagonal(1, 2);
    let (shade_corner13, light_corner13) = diagonal(1, 3);

    let mut light_center = sampler.light_coords(center);
    let next = offset(center, direction);
    if face_cubic || !sampler.solid_render(next) {
        light_center = sampler.light_coords(next);
    }
    let shade_center = if face_cubic {
        sampler.shade_brightness(base)
    } else {
        sampler.shade_brightness(center)
    };

    let levels = [
        (shade[3] + shade[0] + shade_corner03 + shade_center) * 0.25,
        (shade[2] + shade[0] + shade_corner02 + shade_center) * 0.25,
        (shade[2] + shade[1] + shade_corner12 + shade_center) * 0.25,
        (shade[3] + shade[1] + shade_corner13 + shade_center) * 0.25,
    ];
    let blends = [
        light_coords_util::smooth_blend(light[3], light[0], light_corner03, light_center),
        light_coords_util::smooth_blend(light[2], light[0], light_corner02, light_center),
        light_coords_util::smooth_blend(light[2], light[1], light_corner12, light_center),
        light_coords_util::smooth_blend(light[3], light[1], light_corner13, light_center),
    ];
    let remap = ambient_vertex_remap(direction);
    let directional = directional_brightness(shade_direction);
    let mut out = QuadLighting {
        brightness: [0.0; 4],
        light_coords: [0; 4],
    };
    for i in 0..4 {
        out.brightness[remap[i]] = levels[i] * directional;
        out.light_coords[remap[i]] = blends[i];
    }
    out
}

/// OG prepareQuadFlat: light coords from the adjacent
/// position for a cubic face (else the centre), brightness
/// is directional only.
pub fn prepare_quad_flat(
    sampler: &dyn LightSampler,
    center: [i32; 3],
    direction: Direction,
    face_cubic: bool,
    shade_direction: Direction,
) -> QuadLighting {
    let light_pos = if face_cubic {
        offset(center, direction)
    } else {
        center
    };
    QuadLighting {
        brightness: [directional_brightness(shade_direction); 4],
        light_coords: [sampler.light_coords(light_pos); 4],
    }
}

/// Quad diagonal choice for smooth/AO quads. OG
/// 26.4.1 has NO AO-based flip: FaceInfo fixes the
/// baked vertex order and the sequential index buffer
/// triangulates (0,1,2)(2,3,0), so the diagonal always
/// connects vertices 0-2 (verified decompiling
/// FaceInfo/FaceBakery/BlockModelLighter 2026-12-31;
/// our face_corner order already matches FaceInfo).
/// Jayson reported cave triangle/arrow seams from that
/// fixed diagonal interpolating across a bright pair;
/// this is the stated deviation he asked for: flip the
/// diagonal to 1-3 when the 0-2 pair is brighter than
/// the 1-3 pair by AO brightness + smooth light level,
/// so interpolation runs through the darker pair.
/// Rotating the vertex order by one preserves winding,
/// UVs and per-vertex lighting.
pub fn should_flip_quad(brightness: [f32; 4], light_coords: [i32; 4]) -> bool {
    // I2: score estimates the vertex's final brightness
    // as AO brightness x lightmap brightness (OG
    // Lightmap.getBrightness curve v/(4-3v) on the max
    // of block/sky), not their sum — the sum chose the
    // wrong diagonal when AO and light disagreed,
    // leaving triangle seams on sand.
    let score = |i: usize| -> f32 {
        let block = light_coords_util::smooth_block(light_coords[i]) as f32 / 240.0;
        let sky = light_coords_util::smooth_sky(light_coords[i]) as f32 / 240.0;
        let v = block.max(sky);
        brightness[i] * (v / (4.0 - 3.0 * v))
    };
    score(0) + score(2) > score(1) + score(3)
}
