//! H render stream tests: sky/fog/water/hand/shadow/
//! crumbling/biome-blend/AO-flip/lighting fixtures.
//! Expectations traced from OG 26.4.1 classes decompiled
//! individually 2026-12-31 (SkyRenderer, RenderPipelines,
//! BlendFunction, LevelRenderer, LevelExtractor,
//! FluidRenderer, BiomeColors, ClientLevel, Options,
//! EntityRenderer.extractShadow, LiquidBlock).

use mcrust::net::minecraft::client::options::Options;
use mcrust::net::minecraft::client::renderer::biome_colors::calculate_block_tint;
use mcrust::net::minecraft::client::renderer::block::block_model_lighter::should_flip_quad;
use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::block::fluid_renderer::{
    is_still, side_brightness, side_uvs, top_uvs,
};
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::SectionCompiler;
use mcrust::net::minecraft::client::renderer::feature::shadow_feature_renderer::{
    shadow_quads, ShadowWorld,
};
use mcrust::net::minecraft::client::renderer::first_person_hands_and_items_renderer::{
    held_item_pose, HandRenderState,
};
use mcrust::net::minecraft::client::renderer::fog::environment::fog_environment::{
    FOG_COLOR, SKY_COLOR,
};
use mcrust::net::minecraft::client::renderer::fog::fog_renderer::{apply_fog, FogRenderer};
use mcrust::net::minecraft::client::renderer::level_renderer::{
    camera_entity_extracted, crumbling_quads, destroy_stage,
};
use mcrust::net::minecraft::client::renderer::lightmap_render_state_extractor::lightmap_color;
use mcrust::net::minecraft::client::renderer::sky_renderer::{
    sky_disc_color, sky_disc_quads, sky_occluder_alpha, sky_occluder_quads, star_quads,
    sun_moon_quads, CELESTIAL_DISTANCE,
};
use mcrust::net::minecraft::client::renderer::state::lightmap_render_state::LightmapRenderState;
use mcrust::net::minecraft::util::light_coords_util;
use mcrust::net::minecraft::world::level::block::block::BlockKind;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};
use mcrust::platform::day_cycle::DayState;
use mcrust::platform::render_math::{light_coords, BlendMode, PoseStack};
use std::path::PathBuf;
use std::rc::Rc;

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

fn day() -> DayState {
    DayState {
        tick: 6000,
        sky_light_level_multiplier: 1.0,
        sky_darken: 0,
        fog_color_multiplier: [1.0; 3],
        sky_color_multiplier: [1.0; 3],
        sky_light_color_multiplier: [1.0; 3],
        sky_light_factor: 1.0,
        sun_angle_deg: 0.0,
        moon_angle_deg: 180.0,
        star_angle_deg: 0.0,
        star_brightness: 0.0,
        sunrise_color: [0.0, 1.0, 0.9, 0.2],
    }
}

#[test]
fn celestial_overlay_blend_and_angular_size() {
    // Sun/moon textures are opaque black with a bright
    // centre; OG CELESTIAL pipeline blend is OVERLAY
    // (SRC_ALPHA, ONE), not TRANSLUCENT.
    let quads = sun_moon_quads([0.0, 64.0, 0.0], &day(), 6000);
    assert_eq!(quads.len(), 2);
    for quad in &quads {
        assert!(quad.blend);
        assert_eq!(quad.blend_mode, BlendMode::Overlay);
        assert!(!quad.depth_write);
        assert!(!quad.apply_fog);
        assert!(!quad.apply_lightmap);
    }
    // Sun angular size: OG size 30 at height 100, scaled
    // to CELESTIAL_DISTANCE: quad width = 80*30/100 = 24.
    let sun = &quads[0];
    let width = (sun.vertices[2].pos[0] - sun.vertices[0].pos[0]).abs()
        + (sun.vertices[2].pos[2] - sun.vertices[0].pos[2]).abs();
    assert!(width > 20.0, "sun quad width {width}");
    let dist = {
        let c = sun.vertices[0].pos;
        ((c[0]).powi(2) + (c[1] - 64.0).powi(2) + c[2].powi(2)).sqrt()
    };
    assert!(dist > CELESTIAL_DISTANCE * 0.9 && dist < CELESTIAL_DISTANCE * 1.2);
    // Stars also OVERLAY.
    let mut night = day();
    night.star_brightness = 0.5;
    let stars = star_quads([0.0; 3], &night);
    assert!(!stars.is_empty());
    assert!(stars.iter().all(|q| q.blend_mode == BlendMode::Overlay));
}

#[test]
fn sky_disc_rim_is_fog_colour_and_occluder_alpha() {
    // Render distance 3 chunks: FogSkyEnd = 48.
    let fog = FogRenderer::new().compute_fog(3, 32, &day(), [0.0, 0.0, -1.0]);
    assert!(approx(fog.sky_end, 48.0));
    let fog_rgb = [fog.color[0], fog.color[1], fog.color[2]];
    // Rim colour == fog colour exactly: chunk edge
    // (fully fogged at render distance) meets horizon
    // with no wedge/band.
    let rim = sky_disc_color(SKY_COLOR, fog_rgb, fog.sky_end, 512.0);
    assert_eq!([rim[0], rim[1], rim[2]], fog_rgb);
    // Terrain at render-distance end is fully fog.
    let edge = apply_fog([0.2, 0.4, 0.1, 1.0], &fog, [48.0, 0.0, 0.0]);
    assert!(approx(edge[0], fog_rgb[0]) && approx(edge[1], fog_rgb[1]));
    // Centre: mix by 16/48 toward fog.
    let centre = sky_disc_color(SKY_COLOR, fog_rgb, fog.sky_end, 0.0);
    let expect = SKY_COLOR[0] + (fog_rgb[0] - SKY_COLOR[0]) * (16.0 / 48.0);
    assert!(approx(centre[0], expect));
    // Disc quads: no blend/depth, rim verts fog colour.
    let disc = sky_disc_quads([0.0, 64.0, 0.0], SKY_COLOR, fog_rgb, fog.sky_end);
    assert!(!disc.is_empty());
    assert!(disc
        .iter()
        .all(|q| !q.blend && !q.depth_write && !q.depth_test));
    assert!(disc
        .iter()
        .flat_map(|q| q.vertices.iter())
        .any(|v| approx(v.color[0], fog_rgb[0]) && approx(v.color[1], fog_rgb[1])));
    // Occluder smoothstep -1..-8 degrees.
    assert!(approx(sky_occluder_alpha(0.0), 0.0));
    assert!(approx(sky_occluder_alpha(-1.0), 0.0));
    assert!(approx(sky_occluder_alpha(-8.0), 1.0));
    assert!(approx(sky_occluder_alpha(-30.0), 1.0));
    let mid = sky_occluder_alpha(-4.5);
    assert!(mid > 0.4 && mid < 0.6);
    let occluder = sky_occluder_quads([0.0, 64.0, 0.0], fog_rgb);
    assert!(occluder
        .iter()
        .all(|q| q.blend && q.blend_mode == BlendMode::Translucent && q.depth_test));
}

#[test]
fn fog_colour_formula_small_render_distance() {
    // AtmosphericFogEnvironment.getBaseColor at render
    // distance 3: mix = 1 - clampedLerp(3/32, .25, 1)^.25
    // toward sky, so fog is paler than sky — which is
    // exactly why clear/disc must use fog at horizon.
    let fog = FogRenderer::new().compute_fog(3, 32, &day(), [0.0, 0.0, -1.0]);
    assert!(fog.color[0] > SKY_COLOR[0] && fog.color[0] < FOG_COLOR[0]);
    assert!(approx(fog.render_distance_end, 48.0));
    assert!(approx(fog.render_distance_start, 48.0 - 4.8));
    assert!(approx(fog.environmental_end, 1024.0));
}

#[test]
fn fluid_uv_windows_and_brightness() {
    assert!(is_still(0.0, 0.0));
    assert_eq!(
        top_uvs(0.0, 0.0),
        [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]
    );
    // Flow east (+x): angle = atan2(0,1)-pi/2 = -pi/2,
    // s=-0.25, c=0: window rotated, all UVs in centre
    // half [0.25, 0.75].
    let uvs = top_uvs(1.0, 0.0);
    for uv in uvs {
        assert!(uv[0] >= 0.25 - 1e-6 && uv[0] <= 0.75 + 1e-6);
        assert!(uv[1] >= 0.25 - 1e-6 && uv[1] <= 0.75 + 1e-6);
    }
    assert!(approx(uvs[0][0], 0.75) && approx(uvs[0][1], 0.25));
    // Flow south (+z) differs from east (direction kept).
    assert_ne!(top_uvs(0.0, 1.0), uvs);
    // Side window u 0..0.5, v (1-h)*0.5..0.5.
    let side = side_uvs(0.8888889, 0.5);
    assert!(approx(side[0][0], 0.0) && approx(side[1][0], 0.5));
    assert!(approx(side[0][1], (1.0 - 0.8888889) * 0.5));
    assert!(approx(side[1][1], 0.25));
    assert!(approx(side[2][1], 0.5) && approx(side[3][1], 0.5));
    assert!(approx(side_brightness(true), 0.8));
    assert!(approx(side_brightness(false), 0.6));
}

#[test]
fn shadow_gate_and_alpha_fade() {
    // Local player: FP no shadow, detached yes.
    assert!(!camera_entity_extracted(true, false, false));
    assert!(camera_entity_extracted(true, true, false));
    assert!(camera_entity_extracted(true, false, true));
    assert!(camera_entity_extracted(false, false, false));

    struct Ground;
    impl ShadowWorld for Ground {
        fn is_full_cube(&self, _x: i32, y: i32, _z: i32) -> bool {
            y == 63
        }
        fn raw_brightness(&self, _x: i32, _y: i32, _z: i32) -> i32 {
            15
        }
    }
    // Standing on ground y=64: pieces on block tops at
    // y=64 exactly (coplanar), alpha = pow*0.5*brightness
    // with pow ~1 (camera at entity) => ~0.5.
    let quads = shadow_quads(&Ground, [0.5, 64.0, 0.5], [0.5, 65.62, 0.5], 0.5, 1.0);
    assert!(!quads.is_empty());
    for quad in &quads {
        assert!(quad.blend && quad.blend_mode == BlendMode::Translucent);
        assert!(!quad.depth_write);
        for v in &quad.vertices {
            assert!(approx(v.pos[1], 64.0));
            assert!(v.color[3] > 0.3 && v.color[3] <= 0.5);
        }
    }
    // High above ground: pow/depth fade kills pieces
    // (search depth min(pow/0.5-1, radius)).
    let high = shadow_quads(&Ground, [0.5, 72.0, 0.5], [0.5, 73.62, 0.5], 0.5, 1.0);
    assert!(high.is_empty());
    // Dark (brightness <= 3): no pieces.
    struct Dark;
    impl ShadowWorld for Dark {
        fn is_full_cube(&self, _x: i32, y: i32, _z: i32) -> bool {
            y == 63
        }
        fn raw_brightness(&self, _x: i32, _y: i32, _z: i32) -> i32 {
            3
        }
    }
    assert!(shadow_quads(&Dark, [0.5, 64.0, 0.5], [0.5, 65.62, 0.5], 0.5, 1.0).is_empty());
}

#[test]
fn crumbling_multiply_stage_and_state() {
    assert_eq!(destroy_stage(0.0), None);
    assert_eq!(destroy_stage(0.05), Some(0));
    assert_eq!(destroy_stage(0.55), Some(5));
    assert_eq!(destroy_stage(0.99), Some(9));
    assert_eq!(destroy_stage(1.0), Some(9));
    let quads = crumbling_quads((3, 64, -2), 5, light_coords(0, 15));
    assert_eq!(quads.len(), 6);
    for quad in &quads {
        assert_eq!(quad.texture, "block/destroy_stage_5");
        assert_eq!(quad.blend_mode, BlendMode::Crumbling);
        assert!(quad.blend && quad.polygon_offset);
        assert!(!quad.depth_write && quad.depth_test);
        assert!(approx(quad.alpha_cutoff, 0.1));
        // White vertex colour: darkening is the multiply
        // blend (2*src*dst), not a grey wash.
        assert_eq!(quad.vertices[0].color, [1.0, 1.0, 1.0, 1.0]);
    }
    assert!(crumbling_quads((0, 0, 0), 10, [0.0; 2]).is_empty());
}

#[test]
fn biome_blend_average_and_option() {
    // Default 2, range 0..7, persisted option exists.
    let options = Options::new();
    assert_eq!(options.biome_blend_radius(), 2);
    // Radius 0: single column.
    let red = [1.0, 0.0, 0.0];
    let green = [0.0, 1.0, 0.0];
    let at = |x: i32, _y: i32, _z: i32| if x < 0 { red } else { green };
    assert_eq!(calculate_block_tint(0, [-1, 64, 0], &at), red);
    // Radius 2 at x=0: columns x=-2..2, 2 red + 3 green
    // per row, 25 total: R = (2*5*255)/25 = 102,
    // G = (3*5*255)/25 = 153 (integer division).
    let blended = calculate_block_tint(2, [0, 64, 0], &at);
    assert!(approx(blended[0], 102.0 / 255.0));
    assert!(approx(blended[1], 153.0 / 255.0));
    assert!(approx(blended[2], 0.0));
    // Smooth transition: x=-1 is redder than x=0, x=1
    // greener — no hard border step.
    let left = calculate_block_tint(2, [-1, 64, 0], &at);
    let right = calculate_block_tint(2, [1, 64, 0], &at);
    assert!(left[0] > blended[0] && blended[0] > right[0]);
    // Radius clamps to 7.
    let wide = calculate_block_tint(99, [0, 64, 0], &at);
    let seven = calculate_block_tint(7, [0, 64, 0], &at);
    assert_eq!(wide, seven);
}

#[test]
fn ao_quad_flip_diagonal() {
    let bright = light_coords_util::smooth_pack(240, 240);
    let dark = light_coords_util::smooth_pack(0, 0);
    // Bright pair on 0-2 diagonal: flip to darker 1-3.
    assert!(should_flip_quad(
        [1.0, 0.2, 1.0, 0.2],
        [bright, dark, bright, dark]
    ));
    // Bright pair already on 1-3: keep.
    assert!(!should_flip_quad(
        [0.2, 1.0, 0.2, 1.0],
        [dark, bright, dark, bright]
    ));
    // Uniform: keep OG diagonal.
    assert!(!should_flip_quad([0.8; 4], [bright; 4]));
}

#[test]
fn lightmap_cave_darkness_and_day() {
    let state = LightmapRenderState {
        needs_update: false,
        block_factor: 1.4,
        block_light_tint: [1.0, 0xD8 as f32 / 255.0, 0x8C as f32 / 255.0],
        sky_factor: 1.0,
        sky_light_color: [1.0; 3],
        ambient_color: [10.0 / 255.0; 3],
        brightness: 0.5,
        darkness_effect_scale: 0.0,
        night_vision_effect_intensity: 0.0,
        night_vision_color: [0.6; 3],
        boss_overlay_world_darkening: 0.0,
    };
    // Cave: block 0 sky 0 => ambient only, notGamma
    // lifted by gamma 0.5: ~0.09, no flat grey wash.
    let cave = lightmap_color(&state, light_coords(0, 0));
    assert!(cave[0] > 0.03 && cave[0] < 0.15, "cave {cave:?}");
    // Daylight sky 15: full bright.
    let day = lightmap_color(&state, light_coords(0, 15));
    assert!(day[0] > 0.95);
    // Torch block 14 in cave: warm, brighter than cave.
    let torch = lightmap_color(&state, light_coords(14, 0));
    assert!(torch[0] > cave[0] + 0.3 && torch[0] > torch[2]);
    // Monotonic in sky level.
    let mut prev = -1.0;
    for level in 0..=15 {
        let c = lightmap_color(&state, light_coords(0, level))[0];
        assert!(c >= prev);
        prev = c;
    }
}

#[test]
fn held_leaves_constant_tint_and_hand_pose() {
    // Hand pose: OG applyItemArmTransform translation.
    let state = HandRenderState {
        main_empty: false,
        ..Default::default()
    };
    let pose = held_item_pose(&state, false);
    let m = pose.last().0;
    assert!(approx(m[12], 0.56) && approx(m[13], -0.52) && approx(m[14], -0.72));

    // Held oak leaves: constant item tint #48b518 on
    // tintindex faces, alpha cutoff 0.1 (item pipeline).
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let jar = root.join("research/original/client.jar");
    let dest = std::env::temp_dir().join("mcrust-h-test-data");
    let bytes = std::fs::read(&jar).expect("research JAR present");
    extract_client_data(&bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    let read = |rel: &str| std::fs::read_to_string(dest.join(rel)).ok();
    let models = BlockStateModelSet::from_sources(
        &STARTER_BLOCKS,
        &|b| read(&format!("assets/minecraft/blockstates/{b}.json")),
        &|m| read(&format!("assets/minecraft/models/{m}.json")),
    )
    .unwrap();
    // Display transform firstperson_righthand from
    // block/block: rotation [0,45,0], scale 0.40.
    let model = models
        .model_by_id("block/oak_leaves")
        .expect("leaves model");
    let mut display_pose = PoseStack::new();
    model
        .display
        .get_transform("firstperson_righthand")
        .apply(false, &mut display_pose);
    let origin = display_pose.last().transform_point([0.5, 0.5, 0.5]);
    assert!(
        origin.iter().all(|v| v.abs() < 0.01),
        "display centre {origin:?}"
    );
    let corner = display_pose.last().transform_point([1.0, 1.0, 1.0]);
    let extent = (corner[0].powi(2) + corner[2].powi(2)).sqrt();
    assert!(extent > 0.2 && extent < 0.35, "scaled extent {extent}");

    let registries = Rc::new(
        mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries::bootstrap(
        ),
    );
    let compiler = SectionCompiler::new(models, registries);
    let quads = compiler.item_model_quads(
        "block/oak_leaves",
        BlockKind::Leaves,
        PoseStack::new().last(),
        light_coords(0, 15),
    );
    assert_eq!(quads.len(), 6);
    for quad in &quads {
        assert_eq!(quad.texture, "block/oak_leaves");
        assert!(approx(quad.alpha_cutoff, 0.1));
        let c = quad.vertices[0].color;
        // Green channel dominant (tint #48b518 * shade):
        // not grey/blue untinted leaves.
        assert!(c[1] > c[0] * 2.0 && c[1] > c[2] * 4.0, "leaves tint {c:?}");
    }
}
