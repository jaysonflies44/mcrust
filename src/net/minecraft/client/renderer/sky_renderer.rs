//! Partial port of `net/minecraft/client/renderer/SkyRenderer`
//! — G7, TESTED_PARTIAL (tests/g7_lighting.rs).
//!
//! Decompiled individually 2026-12-31: sky disc, sunrise/
//! sunset fan (16 steps), sun (size 30, height 100), moon
//! (size 20, height 100, phase texture), stars (1500,
//! distance 100) with celestial transform rotate Y -90,
//! rotate X by angle, translate Y +100, scale (size,1,size).
//! McRust adaptation (stated): geometry is scaled to a
//! radius inside the far plane around the camera while
//! preserving angular size (sun 30/100, moon 20/100), drawn
//! first with depth write off. H fix (2026-12-31,
//! re-decompiled SkyRenderer + RenderPipelines.sky +
//! BlendFunction + sky.fsh/sky_occluder.fsh): sun/moon/
//! stars use BlendFunction.OVERLAY (SRC_ALPHA, ONE) —
//! their textures are opaque black with a bright centre,
//! so the old TRANSLUCENT blend drew a huge black
//! rectangle (Jayson shot); the sky disc (radius 512,
//! y 16, sky.fsh fog 0..FogSkyEnd toward fog colour)
//! and sky occluder (fog colour, alpha smoothstep
//! -1deg..-8deg below horizon) are now real geometry
//! (`sky_disc_quads` drawn before terrain and
//! `sky_occluder_quads` after terrain by the platform
//! renderer, matching LevelRenderer clear=fog colour,
//! sky, then solid; celestial after terrain depth-tested
//! is the stated equivalent, except a below-horizon sun
//! is not fog-blended by the occluder). Moon phase from
//! day count: phase = (dayTime / 24000) % 8 in OG order
//! full, waning gibbous, third quarter, waning crescent,
//! new, waxing crescent, first quarter, waxing gibbous.

use crate::platform::day_cycle::DayState;
use crate::platform::render_math::{BlendMode, DynamicQuad, DynamicVertex, PoseStack};

pub const SUN_TEXTURE: &str = "environment/celestial/sun";
pub const MOON_TEXTURES: [&str; 8] = [
    "environment/celestial/moon/full_moon",
    "environment/celestial/moon/waning_gibbous",
    "environment/celestial/moon/third_quarter",
    "environment/celestial/moon/waning_crescent",
    "environment/celestial/moon/new_moon",
    "environment/celestial/moon/waxing_crescent",
    "environment/celestial/moon/first_quarter",
    "environment/celestial/moon/waxing_gibbous",
];
/// Scaled celestial distance (OG 100, scaled to fit far).
pub const CELESTIAL_DISTANCE: f32 = 80.0;

pub fn moon_phase_index(game_time: i64) -> usize {
    (game_time.div_euclid(24000)).rem_euclid(8) as usize
}

fn quad(
    texture: &str,
    pose: &PoseStack,
    corners: [[f32; 3]; 4],
    uvs: [[f32; 2]; 4],
    color: [f32; 4],
) -> DynamicQuad {
    quad_mode(texture, pose, corners, uvs, color, BlendMode::Translucent)
}

fn quad_mode(
    texture: &str,
    pose: &PoseStack,
    corners: [[f32; 3]; 4],
    uvs: [[f32; 2]; 4],
    color: [f32; 4],
    blend_mode: BlendMode,
) -> DynamicQuad {
    let matrix = pose.last();
    let mut vertices = [DynamicVertex::new([0.0; 3], [0.0; 2], color, [0.0; 2]); 4];
    for i in 0..4 {
        vertices[i].pos = matrix.transform_point(corners[i]);
        vertices[i].uv = uvs[i];
    }
    let mut quad = DynamicQuad::new(texture, vertices);
    quad.blend = true;
    quad.blend_mode = blend_mode;
    quad.depth_write = false;
    quad.depth_test = true; // I2: drawn before terrain (OG SkyRenderer order), depth buffer still clear
    quad.cull = false;
    quad.apply_fog = false;
    quad.apply_lightmap = false;
    quad
}

fn celestial_pose(camera_pos: [f32; 3], angle_deg: f32) -> PoseStack {
    let mut pose = PoseStack::new();
    pose.translate(camera_pos[0], camera_pos[1], camera_pos[2]);
    pose.rotate_y_deg(-90.0);
    pose.rotate_x_deg(angle_deg);
    pose.translate(0.0, CELESTIAL_DISTANCE, 0.0);
    pose
}

/// Sun + moon quads for the day state. Angular size is
/// OG size/height (30/100 sun, 20/100 moon).
pub fn sun_moon_quads(camera_pos: [f32; 3], day: &DayState, game_time: i64) -> Vec<DynamicQuad> {
    let mut out = Vec::new();
    let sun_half = CELESTIAL_DISTANCE * 30.0 / 100.0 / 2.0;
    let pose = celestial_pose(camera_pos, day.sun_angle_deg);
    out.push(quad_mode(
        SUN_TEXTURE,
        &pose,
        [
            [-sun_half, 0.0, -sun_half],
            [-sun_half, 0.0, sun_half],
            [sun_half, 0.0, sun_half],
            [sun_half, 0.0, -sun_half],
        ],
        [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]],
        [1.0, 1.0, 1.0, 1.0],
        BlendMode::Overlay,
    ));
    let moon_half = CELESTIAL_DISTANCE * 20.0 / 100.0 / 2.0;
    let pose = celestial_pose(camera_pos, day.moon_angle_deg);
    out.push(quad_mode(
        MOON_TEXTURES[moon_phase_index(game_time)],
        &pose,
        [
            [-moon_half, 0.0, -moon_half],
            [-moon_half, 0.0, moon_half],
            [moon_half, 0.0, moon_half],
            [moon_half, 0.0, -moon_half],
        ],
        [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]],
        [1.0, 1.0, 1.0, 1.0],
        BlendMode::Overlay,
    ));
    out
}

/// Sunrise/sunset fan subset: 16-step fan around the sun
/// azimuth with the timeline colour; alpha <= 0.001 is
/// skipped exactly as OG.
pub fn sunrise_quads(camera_pos: [f32; 3], day: &DayState) -> Vec<DynamicQuad> {
    let alpha = day.sunrise_color[0];
    if alpha <= 0.001 {
        return Vec::new();
    }
    let mut pose = PoseStack::new();
    pose.translate(camera_pos[0], camera_pos[1], camera_pos[2]);
    pose.rotate_x_deg(90.0);
    let angle = if day.sun_angle_deg.to_radians().sin() < 0.0 {
        180.0
    } else {
        0.0
    };
    pose.rotate_z_deg(angle + 90.0);
    pose.scale(1.0, 1.0, alpha);
    let radius = CELESTIAL_DISTANCE * 1.2;
    // I2: OG buildSunriseFan vertex colours are centre
    // ARGB.white(1.0) and ring ARGB.white(0.0), modulated
    // by the sunrise colour uniform — a gradient fading
    // to transparent at the rim. The old uniform alpha on
    // every vertex drew a solid orange fan whose rim was
    // the thin orange line at the horizon.
    let centre_color = [
        day.sunrise_color[1],
        day.sunrise_color[2],
        day.sunrise_color[3],
        alpha,
    ];
    let ring_color = [
        day.sunrise_color[1],
        day.sunrise_color[2],
        day.sunrise_color[3],
        0.0,
    ];
    let mut out = Vec::new();
    let steps = 16;
    for i in 0..steps {
        let a0 = (i as f32 / steps as f32) * std::f32::consts::TAU;
        let a1 = ((i + 1) as f32 / steps as f32) * std::f32::consts::TAU;
        // OG fan: centre (0,100,0) scaled here, ring
        // radius 120 in x/y, z = -cos(angle)*40 (scaled).
        let centre = [0.0, CELESTIAL_DISTANCE, 0.0];
        let p0 = [
            a0.sin() * radius,
            a0.cos() * radius,
            -a0.cos() * radius / 3.0,
        ];
        let p1 = [
            a1.sin() * radius,
            a1.cos() * radius,
            -a1.cos() * radius / 3.0,
        ];
        let mut fan = quad(
            "",
            &pose,
            [centre, p0, p1, centre],
            [[0.0; 2]; 4],
            centre_color,
        );
        fan.vertices[1].color = ring_color;
        fan.vertices[2].color = ring_color;
        out.push(fan);
    }
    out
}

/// Deterministic star field subset: OG 1500 stars at
/// distance 100, size 0.15+rand*0.1, random unit-sphere
/// directions. McRust uses a fixed-seed splitmix stream
/// (stated; OG uses its own random source) and only
/// emits stars when brightness > 0. Capped at 400 quads
/// for the G96 (stated perf guard).
pub fn star_quads(camera_pos: [f32; 3], day: &DayState) -> Vec<DynamicQuad> {
    if day.star_brightness <= 0.0 {
        return Vec::new();
    }
    let mut pose = PoseStack::new();
    pose.translate(camera_pos[0], camera_pos[1], camera_pos[2]);
    pose.rotate_y_deg(-90.0);
    pose.rotate_x_deg(day.star_angle_deg);
    let brightness = day.star_brightness;
    let color = [brightness, brightness, brightness, brightness];
    let mut out = Vec::new();
    let mut state = 0x1234_5678_9ABC_DEF0u64;
    let mut next = move || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 40) as f32 / (1u64 << 24) as f32
    };
    let mut emitted = 0;
    while emitted < 400 {
        let x = next() * 2.0 - 1.0;
        let y = next() * 2.0 - 1.0;
        let z = next() * 2.0 - 1.0;
        let len_sq = x * x + y * y + z * z;
        if len_sq <= 0.010000001 || len_sq >= 1.0 {
            continue;
        }
        let len = len_sq.sqrt();
        let dir = [x / len, y / len, z / len];
        let centre = [
            dir[0] * CELESTIAL_DISTANCE,
            dir[1] * CELESTIAL_DISTANCE,
            dir[2] * CELESTIAL_DISTANCE,
        ];
        let size = (0.15 + next() * 0.1) * CELESTIAL_DISTANCE / 100.0;
        // Tangent basis for a small billboard-ish quad.
        let up = if dir[1].abs() > 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let t1 = normalize(cross(dir, up));
        let t2 = cross(dir, t1);
        let mut corners = [[0.0f32; 3]; 4];
        for (i, (sx, sy)) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)]
            .iter()
            .enumerate()
        {
            for axis in 0..3 {
                corners[i][axis] = centre[axis] + (t1[axis] * sx + t2[axis] * sy) * size;
            }
        }
        out.push(quad_mode(
            "",
            &pose,
            corners,
            [[0.0; 2]; 4],
            color,
            BlendMode::Overlay,
        ));
        emitted += 1;
    }
    out
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 0.0 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        v
    }
}

/// Full sky quad set in OG order: sunrise fan, sun/moon,
/// stars (sky disc is the clear colour + fog).
pub fn sky_quads(camera_pos: [f32; 3], day: &DayState, game_time: i64) -> Vec<DynamicQuad> {
    let mut out = sunrise_quads(camera_pos, day);
    out.extend(sun_moon_quads(camera_pos, day, game_time));
    out.extend(star_quads(camera_pos, day));
    out
}

/// OG SkyRenderer.SKY_DISC_RADIUS / buildSkyDisc height.
pub const SKY_DISC_RADIUS: f32 = 512.0;
pub const SKY_DISC_Y: f32 = 16.0;
/// OG occluder angles (default, above min Y, not
/// underwater): DEFAULT_OCCLUSION_START/END_ANGLE.
pub const OCCLUSION_START_ANGLE: f32 = -1.0;
pub const OCCLUSION_END_ANGLE: f32 = -8.0;

/// sky.fsh fog factor for a disc vertex at OG spherical
/// distance `distance`: apply_fog with environmental
/// 0..FogSkyEnd (render-distance term is
/// FogSkyEnd..FogSkyEnd, i.e. 0 below and 1 at/above;
/// the spherical term dominates at disc distances).
pub fn sky_disc_fog_value(distance: f32, sky_end: f32) -> f32 {
    if sky_end <= 0.0 {
        return 1.0;
    }
    (distance / sky_end).clamp(0.0, 1.0)
}

/// Sky disc colour at an OG disc radius: sky colour
/// mixed toward fog colour by the sky.fsh factor. The
/// rim (512) is exactly fog colour for any
/// FogSkyEnd <= 512, which is what hides the chunk edge:
/// fully-fogged terrain and the horizon are the same
/// colour (the old clear=sky-colour left a pale wedge).
pub fn sky_disc_color(
    sky_color: [f32; 3],
    fog_color: [f32; 3],
    sky_end: f32,
    og_radius: f32,
) -> [f32; 4] {
    let distance = (og_radius * og_radius + SKY_DISC_Y * SKY_DISC_Y).sqrt();
    let value = sky_disc_fog_value(distance, sky_end);
    [
        sky_color[0] + (fog_color[0] - sky_color[0]) * value,
        sky_color[1] + (fog_color[1] - sky_color[1]) * value,
        sky_color[2] + (fog_color[2] - sky_color[2]) * value,
        1.0,
    ]
}

/// OG buildSkyDisc geometry (centre + 8 rim segments at
/// radius 512, y 16), scaled to CELESTIAL_DISTANCE
/// preserving angles, with intermediate rings so vertex
/// colour interpolation tracks the per-fragment fog
/// varying. No blend, no depth write/test: drawn first
/// over the fog-colour clear, terrain overwrites it.
pub fn sky_disc_quads(
    camera_pos: [f32; 3],
    sky_color: [f32; 3],
    fog_color: [f32; 3],
    sky_end: f32,
) -> Vec<DynamicQuad> {
    let scale = CELESTIAL_DISTANCE / SKY_DISC_RADIUS;
    let y = camera_pos[1] + SKY_DISC_Y * scale;
    // OG radii of the rings; 0 = centre fan.
    let rings = [0.0f32, 64.0, 128.0, 256.0, SKY_DISC_RADIUS];
    let segments = 8usize;
    let point = |ring: usize, segment: usize| -> ([f32; 3], [f32; 4]) {
        let og_radius = rings[ring];
        // OG rim order: i = -180..=180 step 45,
        // x = signum(y)*512*cos(i), z = 512*sin(i).
        let angle = (-180.0 + 45.0 * segment as f32).to_radians();
        let radius = og_radius * scale;
        (
            [
                camera_pos[0] + radius * angle.cos(),
                y,
                camera_pos[2] + radius * angle.sin(),
            ],
            sky_disc_color(sky_color, fog_color, sky_end, og_radius),
        )
    };
    let mut out = Vec::new();
    for ring in 0..rings.len() - 1 {
        for segment in 0..segments {
            let next = (segment + 1) % segments;
            let corners = [
                point(ring, segment),
                point(ring + 1, segment),
                point(ring + 1, next),
                point(ring, next),
            ];
            let mut quad = DynamicQuad::new(
                "",
                corners.map(|(pos, color)| DynamicVertex::new(pos, [0.0; 2], color, [0.0; 2])),
            );
            quad.blend = false;
            quad.depth_write = false;
            quad.depth_test = false;
            quad.cull = false;
            quad.apply_fog = false;
            quad.apply_lightmap = false;
            out.push(quad);
        }
    }
    out
}

/// sky_occluder.fsh alpha: smoothstep(start, end, angle)
/// with start > end (GLSL formula form): 0 at/above
/// -1 degree, 1 at/below -8 degrees.
pub fn sky_occluder_alpha(angle_deg: f32) -> f32 {
    let t = ((angle_deg - OCCLUSION_START_ANGLE) / (OCCLUSION_END_ANGLE - OCCLUSION_START_ANGLE))
        .clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Sky occluder as horizon band geometry (OG is a
/// fullscreen pass with the same alpha-by-elevation and
/// fog colour): rings at the smoothstep angles down to
/// the nadir, radius just inside the celestial distance,
/// depth-tested so terrain in front wins. TRANSLUCENT
/// blend, no depth write.
pub fn sky_occluder_quads(camera_pos: [f32; 3], fog_color: [f32; 3]) -> Vec<DynamicQuad> {
    let radius = CELESTIAL_DISTANCE - 1.0;
    let angles = [-1.0f32, -3.0, -5.0, -8.0, -30.0, -90.0];
    let segments = 32usize;
    let point = |angle_deg: f32, segment: usize| -> ([f32; 3], [f32; 4]) {
        let azimuth = (segment as f32 / segments as f32) * std::f32::consts::TAU;
        let elevation = angle_deg.to_radians();
        let horizontal = radius * elevation.cos();
        (
            [
                camera_pos[0] + horizontal * azimuth.cos(),
                camera_pos[1] + radius * elevation.sin(),
                camera_pos[2] + horizontal * azimuth.sin(),
            ],
            [
                fog_color[0],
                fog_color[1],
                fog_color[2],
                sky_occluder_alpha(angle_deg),
            ],
        )
    };
    let mut out = Vec::new();
    for ring in 0..angles.len() - 1 {
        for segment in 0..segments {
            let next = (segment + 1) % segments;
            let corners = [
                point(angles[ring], segment),
                point(angles[ring + 1], segment),
                point(angles[ring + 1], next),
                point(angles[ring], next),
            ];
            let mut quad = DynamicQuad::new(
                "",
                corners.map(|(pos, color)| DynamicVertex::new(pos, [0.0; 2], color, [0.0; 2])),
            );
            quad.blend = true;
            quad.blend_mode = BlendMode::Translucent;
            quad.depth_write = false;
            quad.depth_test = true;
            quad.cull = false;
            quad.apply_fog = false;
            quad.apply_lightmap = false;
            out.push(quad);
        }
    }
    out
}
