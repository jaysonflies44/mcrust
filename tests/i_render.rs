//! Fix batch I stream 2 regression tests: world rendering
//! exactness. Expectations traced from OG 26.4.1 classes
//! decompiled 2026-12-31 (Options, FogRenderer,
//! AtmosphericFogEnvironment, SkyRenderer,
//! HalfTransparentBlock/TransparentBlock/TintedGlassBlock/
//! StainedGlassBlock/IceBlock/LeavesBlock, FluidRenderer,
//! BlockModelLighter, Lightmap, CardinalLighting,
//! LevelRenderer.submitBlockOutline, Window, TallGrassBlock
//! and friends, item/generated display JSON).

use mcrust::net::minecraft::client::options::{OptValue, Options};
use mcrust::net::minecraft::client::renderer::block::block_model_lighter::should_flip_quad;
use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::block::fluid_renderer::{
    is_still, side_uvs, top_uvs,
};
use mcrust::net::minecraft::client::renderer::chunk::chunk_section_layer::ChunkSectionLayer;
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::{
    MeshWorld, SectionCompiler,
};
use mcrust::net::minecraft::client::renderer::fog::fog_renderer::FogRenderer;
use mcrust::net::minecraft::client::renderer::level_renderer::{
    appropriate_line_width, outline_quads, OUTLINE_COLOR,
};
use mcrust::net::minecraft::client::renderer::lightmap_render_state_extractor::lightmap_color;
use mcrust::net::minecraft::client::renderer::sky_renderer::sunrise_quads;
use mcrust::net::minecraft::client::renderer::state::lightmap_render_state::LightmapRenderState;
use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::util::light_coords_util;
use mcrust::net::minecraft::world::level::block::block::BlockKind;
use mcrust::net::minecraft::world::level::block::state::block_state::BlockState;
use mcrust::net::minecraft::world::level::block_getter::BlockGetter;
use mcrust::net::minecraft::world::level::cardinal_lighting::CardinalLighting;
use mcrust::net::minecraft::world::level::clip_context::ClipContext;
use mcrust::net::minecraft::world::level::clip_context__block::ClipContextBlock;
use mcrust::net::minecraft::world::level::clip_context__fluid::ClipContextFluid;
use mcrust::net::minecraft::world::phys::vec3::Vec3;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};
use mcrust::platform::day_cycle::DayState;
use mcrust::platform::render_math::{light_coords, PoseStack};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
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

fn extracted_models() -> BlockStateModelSet {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let jar = root.join("research/original/client.jar");
    static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dest = std::env::temp_dir().join(format!("mcrust-i2-test-data-{n}"));
    let bytes = std::fs::read(&jar).expect("research JAR present");
    extract_client_data(&bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    let read = |rel: &str| std::fs::read_to_string(dest.join(rel)).ok();
    BlockStateModelSet::from_sources(
        &STARTER_BLOCKS,
        &|b| read(&format!("assets/minecraft/blockstates/{b}.json")),
        &|m| read(&format!("assets/minecraft/models/{m}.json")),
    )
    .unwrap()
}

struct TestWorld {
    air: BlockState,
    blocks: HashMap<(i32, i32, i32), BlockState>,
}

impl MeshWorld for TestWorld {
    fn block_state(&self, x: i32, y: i32, z: i32) -> BlockState {
        self.blocks
            .get(&(x, y, z))
            .cloned()
            .unwrap_or_else(|| self.air.clone())
    }
    fn sky_light(&self, _x: i32, _y: i32, _z: i32) -> i32 {
        15
    }
    fn block_light(&self, _x: i32, _y: i32, _z: i32) -> i32 {
        0
    }
}

impl BlockGetter for TestWorld {
    fn get_block_state(&self, pos: BlockPos) -> BlockState {
        self.block_state(pos.get_x(), pos.get_y(), pos.get_z())
    }
}

struct Fixture {
    registries: Rc<BuiltInRegistries>,
    compiler: SectionCompiler,
    air: BlockState,
}

impl Fixture {
    fn new() -> Self {
        let registries = Rc::new(BuiltInRegistries::bootstrap());
        let air = registries
            .block_by_name("air")
            .unwrap()
            .default_block_state();
        let compiler = SectionCompiler::new(extracted_models(), registries.clone());
        Self {
            registries,
            compiler,
            air,
        }
    }
    fn state(&self, name: &str) -> BlockState {
        self.registries
            .block_by_name(name)
            .unwrap()
            .default_block_state()
    }
    fn world(&self, blocks: Vec<((i32, i32, i32), BlockState)>) -> TestWorld {
        TestWorld {
            air: self.air.clone(),
            blocks: blocks.into_iter().collect(),
        }
    }
}

#[test]
fn render_distance_og_range_and_fog_formulas() {
    let mut options = Options::new();
    assert_eq!(options.render_distance(), 12);
    assert_eq!(options.effective_render_distance(), 12);
    options.set("renderDistance", OptValue::Int(8));
    assert_eq!(options.effective_render_distance(), 8);
    options.set("renderDistance", OptValue::Int(32));
    assert_eq!(options.effective_render_distance(), 32);

    // FogRenderer.setupFog: end = rd*16,
    // span = clamp(end/10, 4, 64), start = end - span.
    let fog = FogRenderer::new().compute_fog(12, 32, &day(), [0.0, 0.0, -1.0]);
    assert!(approx(fog.render_distance_end, 192.0));
    assert!(approx(fog.render_distance_start, 172.8));
    let fog2 = FogRenderer::new().compute_fog(2, 32, &day(), [0.0, 0.0, -1.0]);
    assert!(approx(fog2.render_distance_end, 32.0));
    assert!(approx(fog2.render_distance_start, 28.0));
    let fog32 = FogRenderer::new().compute_fog(32, 32, &day(), [0.0, 0.0, -1.0]);
    assert!(approx(fog32.render_distance_end, 512.0));
    assert!(approx(fog32.render_distance_start, 460.8));
}

#[test]
fn sunrise_fan_alpha_gradient() {
    let mut sunset = day();
    sunset.sunrise_color = [0.5, 1.0, 0.5, 0.2];
    sunset.sun_angle_deg = 90.0;
    let quads = sunrise_quads([0.0, 64.0, 0.0], &sunset);
    assert_eq!(quads.len(), 16);
    for quad in &quads {
        // Centre vertices carry the timeline alpha, ring
        // vertices fade to 0 (OG ARGB.white(1)/white(0)).
        assert!(approx(quad.vertices[0].color[3], 0.5));
        assert!(approx(quad.vertices[1].color[3], 0.0));
        assert!(approx(quad.vertices[2].color[3], 0.0));
        assert!(approx(quad.vertices[3].color[3], 0.5));
    }
    // Alpha <= 0.001 skipped exactly as OG.
    assert!(sunrise_quads([0.0; 3], &day()).is_empty());
}

#[test]
fn glass_stack_internal_faces_skipped() {
    let fx = Fixture::new();
    let glass = fx.state("glass");
    // Vertical stack of 3: 4 sides each + top + bottom,
    // no internal horizontal faces.
    let world = fx.world(vec![
        ((8, 64, 8), glass.clone()),
        ((8, 65, 8), glass.clone()),
        ((8, 66, 8), glass.clone()),
    ]);
    let mesh = fx.compiler.compile_section(&world, 0, 4, 0);
    let glass_quads: Vec<_> = mesh
        .quads
        .iter()
        .filter(|q| q.texture == "block/glass")
        .collect();
    assert_eq!(glass_quads.len(), 14, "glass stack quads");
    assert!(glass_quads
        .iter()
        .all(|q| q.layer == ChunkSectionLayer::Translucent));
    // No quad lies in the internal planes y=65 or y=66.
    for quad in &glass_quads {
        let ys: Vec<f32> = quad.vertices.iter().map(|v| v.pos[1]).collect();
        assert!(
            !(ys.iter().all(|y| approx(*y, 65.0)) || ys.iter().all(|y| approx(*y, 66.0))),
            "internal glass face at {ys:?}"
        );
    }
    // Horizontal pair: internal vertical faces skipped.
    let world = fx.world(vec![((8, 64, 8), glass.clone()), ((9, 64, 8), glass)]);
    let mesh = fx.compiler.compile_section(&world, 0, 4, 0);
    let count = mesh
        .quads
        .iter()
        .filter(|q| q.texture == "block/glass")
        .count();
    assert_eq!(count, 10);
}

#[test]
fn skip_rendering_ice_tinted_stained_rules() {
    let registries = BuiltInRegistries::bootstrap();
    let block = |name: &str| registries.block_by_name(name).unwrap();
    // Starter half-transparent set.
    assert!(block("glass").skip_rendering(block("glass"), true));
    assert!(block("ice").skip_rendering(block("ice"), true));
    assert!(block("blue_ice").skip_rendering(block("blue_ice"), true));
    // Different blocks do not skip (tinted vs plain glass
    // is the same rule; tinted/stained are not starter
    // definitions, audited in docs).
    assert!(!block("glass").skip_rendering(block("ice"), true));
    assert!(!block("glass").skip_rendering(block("stone"), true));
    assert!(!block("blue_ice").skip_rendering(block("ice"), true));
    assert!(!block("ice").skip_rendering(block("blue_ice"), true));
    assert!(!block("packed_ice").skip_rendering(block("packed_ice"), true));
    assert!(!block("stone").skip_rendering(block("stone"), true));
    // Leaves: fancy/cutout renders against leaves, fast skips.
    assert!(!block("oak_leaves").skip_rendering(block("oak_leaves"), true));
    assert!(block("oak_leaves").skip_rendering(block("oak_leaves"), false));
    assert!(block("glass").is_half_transparent());
    assert!(block("blue_ice").is_half_transparent());
    assert!(!block("packed_ice").is_half_transparent());
}

#[test]
fn water_flow_uvs_and_textures() {
    // Still: full sprite.
    assert!(is_still(0.0, 0.0));
    assert_eq!(
        top_uvs(0.0, 0.0),
        [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]
    );
    // Flowing east (+x): centre-half window rotated by
    // atan2(0,1)-pi/2.
    let east = top_uvs(1.0, 0.0);
    for uv in east {
        assert!(uv[0] >= 0.25 && uv[0] <= 0.75 && uv[1] >= 0.25 && uv[1] <= 0.75);
    }
    // Opposite flow mirrors the window.
    let west = top_uvs(-1.0, 0.0);
    assert!(approx(east[0][0] + west[0][0], 1.0));
    assert!(approx(east[0][1] + west[0][1], 1.0));
    // Side window: u 0..0.5, v (1-h)*0.5..0.5.
    let side = side_uvs(0.8888889, 0.5);
    assert!(approx(side[0][1], (1.0 - 0.8888889) * 0.5));
    assert!(approx(side[1][0], 0.5) && approx(side[1][1], 0.25));
    assert!(approx(side[2][1], 0.5) && approx(side[3][1], 0.5));
}

#[test]
fn ao_flip_uses_brightness_product() {
    // Diagonal 0-2: AO 1.0 but no light; diagonal 1-3:
    // AO 0.4 with mid light. Sum scoring flips (wrong
    // triangle seam); product scoring does not.
    let brightness = [1.0, 0.4, 1.0, 0.4];
    let dark = light_coords_util::smooth_pack(0, 0);
    let mid = light_coords_util::smooth_pack(0, 120);
    assert!(!should_flip_quad(brightness, [dark, mid, dark, mid]));
    // Uniform bright: no flip; dark corner pair flips.
    let bright = light_coords_util::smooth_pack(0, 240);
    assert!(!should_flip_quad([1.0; 4], [bright; 4]));
    assert!(should_flip_quad(
        [1.0, 0.2, 1.0, 0.2],
        [bright, dark, bright, dark]
    ));
}

#[test]
fn cardinal_lighting_and_cave_lightmap() {
    let c = CardinalLighting::DEFAULT;
    assert!(approx(c.down, 0.5) && approx(c.up, 1.0));
    assert!(approx(c.north, 0.8) && approx(c.south, 0.8));
    assert!(approx(c.west, 0.6) && approx(c.east, 0.6));

    let state = LightmapRenderState {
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
        needs_update: false,
    };
    // Cave sky0/block0: ambient #0a0a0a only, gamma lift.
    let cave = lightmap_color(&state, light_coords(0, 0));
    assert!(cave[0] > 0.03 && cave[0] < 0.15, "cave {cave:?}");
    assert!(approx(cave[0], cave[1]) && approx(cave[1], cave[2]));
    // Sky 15 full bright; block 15 warm.
    assert!(lightmap_color(&state, light_coords(0, 15))[0] > 0.95);
    let torch = lightmap_color(&state, light_coords(8, 0));
    assert!(torch[0] > torch[2], "torch {torch:?}");
    // Monotonic in both axes.
    for axis in 0..2 {
        let mut prev = -1.0;
        for level in 0..=15 {
            let coords = if axis == 0 {
                light_coords(0, level)
            } else {
                light_coords(level, 0)
            };
            let v = lightmap_color(&state, coords)[0];
            assert!(v >= prev);
            prev = v;
        }
    }
}

#[test]
fn outline_shape_plant_and_water() {
    let fx = Fixture::new();
    // Exact OG column boxes (16-space).
    assert_eq!(
        fx.state("short_grass").outline_boxes(),
        &[[2, 0, 2, 14, 13, 14]]
    );
    assert_eq!(
        fx.state("red_shrub").outline_boxes(),
        &[[0, 0, 0, 16, 13, 16]]
    );
    assert_eq!(
        fx.state("brown_mushroom").outline_boxes(),
        &[[5, 0, 5, 11, 6, 11]]
    );
    assert_eq!(
        fx.state("poplar_sapling").outline_boxes(),
        &[[2, 0, 2, 14, 12, 14]]
    );
    assert_eq!(
        fx.state("leaf_litter").outline_boxes(),
        &[[0, 0, 0, 8, 1, 8]]
    );
    assert!(fx.state("water").outline_boxes().is_empty());
    assert!(fx.state("air").outline_boxes().is_empty());
    assert_eq!(fx.state("stone").outline_boxes(), &[[0, 0, 0, 16, 16, 16]]);

    // Ray above short grass (y 64.9, shape top 64.8125)
    // misses the plant and hits the stone behind.
    let world = fx.world(vec![
        ((8, 64, 8), fx.state("short_grass")),
        ((8, 64, 12), fx.state("stone")),
    ]);
    let context = ClipContext::new(
        Vec3::new(8.5, 64.9, 4.5),
        Vec3::new(8.5, 64.9, 16.5),
        ClipContextBlock::Outline,
        ClipContextFluid::None,
    );
    let hit = world.clip(&context);
    assert!(!hit.is_miss());
    assert_eq!(hit.get_block_pos(), BlockPos::new(8, 64, 12));
    // Ray through the plant body hits the plant.
    let context = ClipContext::new(
        Vec3::new(8.5, 64.5, 4.5),
        Vec3::new(8.5, 64.5, 16.5),
        ClipContextBlock::Outline,
        ClipContextFluid::None,
    );
    let hit = world.clip(&context);
    assert_eq!(hit.get_block_pos(), BlockPos::new(8, 64, 8));
    // Water is never the outline target.
    let world = fx.world(vec![
        ((8, 64, 8), fx.state("water")),
        ((8, 64, 12), fx.state("stone")),
    ]);
    let context = ClipContext::new(
        Vec3::new(8.5, 64.5, 4.5),
        Vec3::new(8.5, 64.5, 16.5),
        ClipContextBlock::Outline,
        ClipContextFluid::None,
    );
    assert_eq!(
        world.clip(&context).get_block_pos(),
        BlockPos::new(8, 64, 12)
    );

    // OG line width + colour + depth behaviour.
    assert!(approx(appropriate_line_width(1920), 2.5));
    assert!(approx(appropriate_line_width(960), 2.5));
    assert!(approx(appropriate_line_width(3840), 5.0));
    assert!(approx(OUTLINE_COLOR[3], 102.0 / 255.0));
    let quads = outline_quads(
        (8, 64, 8),
        fx.state("short_grass").outline_boxes(),
        [8.5, 65.6, 4.5],
        70.0,
        1080,
        2.5,
        OUTLINE_COLOR,
    );
    assert_eq!(quads.len(), 12);
    assert!(quads
        .iter()
        .all(|q| q.depth_test && !q.depth_write && q.blend));
    // Top edge at shape top 64 + 13/16, not full cube.
    let max_y = quads
        .iter()
        .flat_map(|q| q.vertices.iter().map(|v| v.pos[1]))
        .fold(f32::MIN, f32::max);
    assert!(max_y < 64.9, "outline top {max_y}");
}

#[test]
fn held_types_scale_and_glass_blend() {
    let fx = Fixture::new();
    // Block display firstperson scale 0.40 (block/block).
    let model = fx
        .compiler
        .models()
        .model_by_id("block/grass_block")
        .expect("grass model");
    let mut pose = PoseStack::new();
    model
        .display
        .get_transform("firstperson_righthand")
        .apply(false, &mut pose);
    let centre = pose.last().transform_point([0.5, 0.5, 0.5]);
    assert!(centre.iter().all(|v| v.abs() < 0.01));
    let top = pose.last().transform_point([0.5, 1.0, 0.5]);
    assert!(approx(top[1], 0.2), "half height {}", top[1]);

    // Held glass blends (force_translucent), 6 faces.
    let quads = fx.compiler.item_model_quads(
        "block/glass",
        BlockKind::Transparent,
        PoseStack::new().last(),
        light_coords(0, 15),
    );
    assert_eq!(quads.len(), 6);
    assert!(quads.iter().all(|q| q.blend && q.alpha_cutoff == 0.0));

    // Generated bucket: flat sprite, firstperson scale
    // 0.68 — extent well under the old scale-1 cross.
    let quads = fx.compiler.generated_item_quads(
        "item/bucket",
        [1.0; 3],
        "firstperson_righthand",
        false,
        PoseStack::new(),
        light_coords(0, 15),
    );
    assert_eq!(quads.len(), 2);
    assert!(quads.iter().all(|q| q.texture == "item/bucket"));
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    for quad in &quads {
        for v in &quad.vertices {
            for axis in 0..3 {
                min[axis] = min[axis].min(v.pos[axis]);
                max[axis] = max[axis].max(v.pos[axis]);
            }
        }
    }
    let extent = (0..3).map(|a| max[a] - min[a]).fold(0.0f32, f32::max);
    assert!(extent > 0.4 && extent < 0.95, "bucket extent {extent}");
}
