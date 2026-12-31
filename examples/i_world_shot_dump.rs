//! Fix batch I stream 2 host screenshot dump (host
//! renders, not phone captures): fog horizon at render
//! distance 12, glass stack, flowing water, held-item
//! scale, far render at render distance 8, cave light.
//! Real seed-42 world radius 8 for fog/far scenes +
//! labelled synthetic fixtures for glass/water/cave.
//! Consumed by tools/i_world_shots.py (same binary
//! format as h_shot_dump). Draw order mirrors OG:
//! fog clear, sky disc, sunrise/celestial, occluder,
//! terrain, hand.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use mcrust::net::minecraft::client::camera::Camera;
use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::chunk::chunk_section_layer::ChunkSectionLayer;
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::{
    MeshWorld, SectionCompiler,
};
use mcrust::net::minecraft::client::renderer::first_person_hands_and_items_renderer::{
    held_item_pose, HandRenderState,
};
use mcrust::net::minecraft::client::renderer::fog::fog_renderer::FogRenderer;
use mcrust::net::minecraft::client::renderer::level_renderer::{outline_quads, OUTLINE_COLOR};
use mcrust::net::minecraft::client::renderer::lightmap_render_state_extractor::LightmapRenderStateExtractor;
use mcrust::net::minecraft::client::renderer::sky_renderer::{
    sky_disc_quads, sky_occluder_quads, sky_quads,
};
use mcrust::net::minecraft::client::renderer::state::lightmap_render_state::LightmapRenderState;
use mcrust::net::minecraft::world::level::block::block::BlockKind;
use mcrust::net::minecraft::world::level::block::state::block_state::BlockState;
use mcrust::net::minecraft::world::level::block::state::properties::property::PropertyValue;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};
use mcrust::platform::day_cycle::{DayCycle, DayState};
use mcrust::platform::png::decode_png;
use mcrust::platform::render_math::{light_coords, BlendMode, DynamicQuad, DynamicVertex, Mat4};
use mcrust::platform::world::PlayableWorld;

fn colormap_tint(data_root: &Path, name: &str, temp: f64, downfall: f64) -> [f32; 3] {
    let path = data_root.join(format!("assets/minecraft/textures/colormap/{name}.png"));
    let img = decode_png(&std::fs::read(path).unwrap()).unwrap();
    let rain = downfall * temp;
    let x = ((1.0 - temp) * 255.0) as usize;
    let y = ((1.0 - rain) * 255.0) as usize;
    let i = (y * 256 + x) * 4;
    [
        img.rgba[i] as f32 / 255.0,
        img.rgba[i + 1] as f32 / 255.0,
        img.rgba[i + 2] as f32 / 255.0,
    ]
}

struct Scene {
    name: &'static str,
    camera: Camera,
    sky: [f32; 3],
    fog_color: [f32; 4],
    fog: [f32; 4],
    lightmap: LightmapRenderState,
    gamma: f32,
    passes: Vec<(u8, bool, Vec<DynamicQuad>)>,
}

fn write_scene(scene: &Scene) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/i-shots");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("mcrust-i-{}.bin", scene.name));
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut header = Vec::new();
    header.extend_from_slice(&scene.camera.pos);
    header.extend_from_slice(&[
        scene.camera.yaw_deg,
        scene.camera.pitch_deg,
        scene.camera.fov_deg,
    ]);
    header.extend_from_slice(&scene.sky);
    header.extend_from_slice(&scene.fog_color);
    header.extend_from_slice(&scene.fog);
    let lm = &scene.lightmap;
    header.extend_from_slice(&[lm.block_factor, lm.sky_factor, scene.gamma]);
    header.extend_from_slice(&lm.sky_light_color);
    header.extend_from_slice(&lm.ambient_color);
    header.extend_from_slice(&lm.block_light_tint);
    for f in &header {
        out.write_all(&f.to_le_bytes()).unwrap();
    }
    let mut total = 0usize;
    for (pass, clear_depth, quads) in &scene.passes {
        for quad in quads {
            let flags = (*pass)
                | if *clear_depth { 2 } else { 0 }
                | if quad.blend { 4 } else { 0 }
                | if quad.depth_write { 8 } else { 0 }
                | if quad.depth_test { 16 } else { 0 }
                | if quad.cull { 32 } else { 0 }
                | if quad.apply_fog { 64 } else { 0 }
                | if quad.apply_lightmap { 128 } else { 0 };
            let mode = match quad.blend_mode {
                BlendMode::Translucent => 0u8,
                BlendMode::Overlay => 1,
                BlendMode::Crumbling => 2,
            };
            out.write_all(&[flags, mode]).unwrap();
            out.write_all(&quad.alpha_cutoff.to_le_bytes()).unwrap();
            out.write_all(&[quad.texture.len() as u8]).unwrap();
            out.write_all(quad.texture.as_bytes()).unwrap();
            for v in &quad.vertices {
                for f in v
                    .pos
                    .iter()
                    .chain(v.uv.iter())
                    .chain(v.color.iter())
                    .chain(v.light.iter())
                {
                    out.write_all(&f.to_le_bytes()).unwrap();
                }
            }
            total += 1;
        }
    }
    out.flush().unwrap();
    eprintln!("scene {} quads {total} -> {}", scene.name, path.display());
}

fn mesh_to_dynamic(
    compiler: &SectionCompiler,
    world: &dyn MeshWorld,
    sections: &[(i32, i32, i32)],
    camera_pos: [f32; 3],
) -> Vec<DynamicQuad> {
    let mut opaque = Vec::new();
    let mut translucent = Vec::new();
    for &(cx, sy, cz) in sections {
        let mesh = compiler.compile_section(world, cx, sy, cz);
        for quad in mesh.quads {
            let vertices = quad.vertices.map(|v| DynamicVertex {
                pos: v.pos,
                uv: v.uv,
                color: v.color,
                light: v.light,
            });
            let mut dq = DynamicQuad::new(quad.texture, vertices);
            match quad.layer {
                ChunkSectionLayer::Solid | ChunkSectionLayer::Cutout => {
                    dq.alpha_cutoff = 0.5;
                    opaque.push(dq);
                }
                ChunkSectionLayer::Translucent => {
                    dq.blend = true;
                    dq.depth_write = false;
                    translucent.push(dq);
                }
            }
        }
    }
    translucent.sort_by(|a, b| {
        let dist = |q: &DynamicQuad| {
            let c = q.vertices[0].pos;
            (c[0] - camera_pos[0]).powi(2)
                + (c[1] - camera_pos[1]).powi(2)
                + (c[2] - camera_pos[2]).powi(2)
        };
        dist(b).partial_cmp(&dist(a)).unwrap()
    });
    opaque.extend(translucent);
    opaque
}

struct FixtureWorld {
    air: BlockState,
    blocks: HashMap<(i32, i32, i32), BlockState>,
    sky: i32,
    block_light: Box<dyn Fn(i32, i32, i32) -> i32>,
}

impl MeshWorld for FixtureWorld {
    fn block_state(&self, x: i32, y: i32, z: i32) -> BlockState {
        self.blocks
            .get(&(x, y, z))
            .cloned()
            .unwrap_or_else(|| self.air.clone())
    }
    fn sky_light(&self, _x: i32, _y: i32, _z: i32) -> i32 {
        self.sky
    }
    fn block_light(&self, x: i32, y: i32, z: i32) -> i32 {
        (self.block_light)(x, y, z)
    }
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let jar = root.join("research/original/client.jar");
    let dest = root.join("target/h-shot-data");
    let jar_bytes = std::fs::read(&jar).expect("research JAR present");
    extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    // Radius 8 real world for fog/far scenes.
    let world = PlayableWorld::build(&dest, 42, 8).unwrap();
    let read = |rel: &str| std::fs::read_to_string(dest.join(rel)).ok();
    let models = BlockStateModelSet::from_sources(
        &STARTER_BLOCKS,
        &|b| read(&format!("assets/minecraft/blockstates/{b}.json")),
        &|m| read(&format!("assets/minecraft/models/{m}.json")),
    )
    .unwrap();
    let mut compiler = SectionCompiler::new(models, world.registries.clone());
    compiler.set_tints(
        colormap_tint(&dest, "grass", 0.8, 0.4),
        colormap_tint(&dest, "foliage", 0.8, 0.4),
    );
    compiler.set_item_grass_tint(colormap_tint(&dest, "grass", 0.5, 1.0));
    compiler.set_ambient_occlusion(true);
    compiler.set_biome_blend_radius(2);

    let day_text = std::fs::read_to_string(dest.join("data/minecraft/timeline/day.json")).unwrap();
    let day_cycle = DayCycle::from_json(&day_text).unwrap();
    let spawn = world.spawn;
    let eye = [
        spawn.get_x() as f32 + 0.5,
        spawn.get_y() as f32 + 1.62,
        spawn.get_z() as f32 + 0.5,
    ];
    eprintln!(
        "spawn {spawn:?} eye {eye:?} center_chunk {:?}",
        world.center_chunk
    );

    let make_scene = |name: &'static str,
                      camera: Camera,
                      day: &DayState,
                      render_distance: i32,
                      passes: Vec<(u8, bool, Vec<DynamicQuad>)>|
     -> Scene {
        let fog_renderer = FogRenderer::new();
        let fog = fog_renderer.compute_fog(render_distance, 32, day, camera.forward());
        let mut extractor = LightmapRenderStateExtractor::new();
        let mut lightmap = LightmapRenderState::default();
        extractor.extract(&mut lightmap, day, 0.5);
        Scene {
            name,
            camera,
            sky: fog_renderer.atmospheric.sky_color(day),
            fog_color: fog.color,
            fog: [
                fog.environmental_start,
                fog.environmental_end,
                fog.render_distance_start,
                fog.render_distance_end,
            ],
            lightmap,
            gamma: 0.5,
            passes,
        }
    };

    // Sky prefix in OG order: disc, celestial, occluder.
    let sky_prefix = |camera: &Camera,
                      day: &DayState,
                      render_distance: i32,
                      game_time: i64|
     -> Vec<DynamicQuad> {
        let fog_renderer = FogRenderer::new();
        let fog = fog_renderer.compute_fog(render_distance, 32, day, camera.forward());
        let fog_rgb = [fog.color[0], fog.color[1], fog.color[2]];
        let mut pass = sky_disc_quads(
            camera.pos,
            fog_renderer.atmospheric.sky_color(day),
            fog_rgb,
            fog.sky_end,
        );
        pass.extend(sky_quads(camera.pos, day, game_time));
        pass.extend(sky_occluder_quads(camera.pos, fog_rgb));
        pass
    };

    let terrain_sections = |radius: i32, camera_pos: [f32; 3], max_dist: f32| {
        let mut sections = Vec::new();
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                for sy in 3..7 {
                    let center = [
                        ((world.center_chunk.x() + dx) * 16 + 8) as f32,
                        (sy * 16 + 8) as f32,
                        ((world.center_chunk.z() + dz) * 16 + 8) as f32,
                    ];
                    let dist_sq =
                        (center[0] - camera_pos[0]).powi(2) + (center[2] - camera_pos[2]).powi(2);
                    if dist_sq <= max_dist * max_dist {
                        sections.push((
                            world.center_chunk.x() + dx,
                            sy,
                            world.center_chunk.z() + dz,
                        ));
                    }
                }
            }
        }
        sections
    };

    // Fog horizon: sunset, render distance 12, looking
    // west toward the setting sun across radius-8 terrain.
    {
        let day = day_cycle.state_at(12300);
        let camera = Camera {
            pos: [eye[0], eye[1] + 14.0, eye[2]],
            yaw_deg: 90.0,
            pitch_deg: 2.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let mut pass = sky_prefix(&camera, &day, 12, 12300);
        pass.extend(mesh_to_dynamic(
            &compiler,
            &world,
            &terrain_sections(8, camera.pos, 200.0),
            camera.pos,
        ));
        write_scene(&make_scene(
            "fog_horizon",
            camera,
            &day,
            12,
            vec![(0, false, pass)],
        ));
    }
    // Far render: noon, render distance 8, elevated view
    // east — far terrain/water inside the radius.
    {
        let day = day_cycle.state_at(6000);
        let camera = Camera {
            pos: [eye[0] - 30.0, eye[1] + 34.0, eye[2]],
            yaw_deg: -90.0,
            pitch_deg: 18.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let mut pass = sky_prefix(&camera, &day, 8, 6000);
        pass.extend(mesh_to_dynamic(
            &compiler,
            &world,
            &terrain_sections(8, camera.pos, 170.0),
            camera.pos,
        ));
        write_scene(&make_scene(
            "far_render",
            camera,
            &day,
            8,
            vec![(0, false, pass)],
        ));
    }

    let state = |name: &str| {
        world
            .registries
            .block_by_name(name)
            .unwrap()
            .default_block_state()
    };
    let air = state("air");
    let day = day_cycle.state_at(6000);

    // Glass stack fixture: 3-high glass column + glass
    // wall on stone, outline on the middle glass.
    {
        let mut blocks = HashMap::new();
        for x in 4..12 {
            for z in 4..12 {
                blocks.insert((x, 63, z), state("stone"));
            }
        }
        for y in 64..67 {
            blocks.insert((7, y, 8), state("glass"));
            blocks.insert((8, y, 8), state("glass"));
            blocks.insert((9, y, 8), state("glass"));
        }
        blocks.insert((7, 64, 10), state("ice"));
        blocks.insert((8, 64, 10), state("ice"));
        blocks.insert((9, 64, 10), state("blue_ice"));
        blocks.insert((10, 64, 10), state("blue_ice"));
        let fixture = FixtureWorld {
            air: air.clone(),
            blocks,
            sky: 15,
            block_light: Box::new(|_, _, _| 0),
        };
        let camera = Camera {
            pos: [8.5, 66.2, 3.0],
            yaw_deg: 0.0,
            pitch_deg: 10.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let mut pass = sky_prefix(&camera, &day, 12, 6000);
        pass.extend(mesh_to_dynamic(
            &compiler,
            &fixture,
            &[(0, 4, 0), (0, 3, 0)],
            camera.pos,
        ));
        pass.extend(outline_quads(
            (8, 65, 8),
            state("glass").outline_boxes(),
            camera.pos,
            70.0,
            720,
            2.5,
            OUTLINE_COLOR,
        ));
        write_scene(&make_scene(
            "glass_stack",
            camera,
            &day,
            12,
            vec![(0, false, pass)],
        ));
    }
    // Water flow fixture: still pool, flowing channel
    // east with falling levels, waterfall lip.
    {
        let mut blocks = HashMap::new();
        for x in 2..14 {
            for z in 4..12 {
                blocks.insert((x, 63, z), state("stone"));
            }
        }
        let water = |level: i32| {
            let block = world.registries.block_by_name("water").unwrap();
            block.set_value(
                &block.default_block_state(),
                "level",
                PropertyValue::Integer(level),
            )
        };
        // Still pool west.
        for x in 3..6 {
            for z in 6..10 {
                blocks.insert((x, 64, z), water(0));
            }
        }
        // Flowing channel east: level rises (height drops).
        for (i, x) in (6..13).enumerate() {
            blocks.insert((x, 64, 7), water((i as i32 + 1).min(7)));
            blocks.insert((x, 64, 8), water((i as i32 + 1).min(7)));
        }
        // Waterfall: falling column at the channel end.
        blocks.insert((13, 64, 7), water(8));
        blocks.insert((13, 63, 7), air.clone());
        blocks.insert((13, 62, 7), water(8));
        blocks.insert((13, 61, 7), water(0));
        let fixture = FixtureWorld {
            air: air.clone(),
            blocks,
            sky: 15,
            block_light: Box::new(|_, _, _| 0),
        };
        let camera = Camera {
            pos: [8.0, 68.5, 1.5],
            yaw_deg: 0.0,
            pitch_deg: 26.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let mut pass = sky_prefix(&camera, &day, 12, 6000);
        pass.extend(mesh_to_dynamic(
            &compiler,
            &fixture,
            &[(0, 4, 0), (0, 3, 0)],
            camera.pos,
        ));
        write_scene(&make_scene(
            "water_flow",
            camera,
            &day,
            12,
            vec![(0, false, pass)],
        ));
    }
    // Hand scale: held grass block main hand, bucket
    // offhand, over the real world.
    {
        let camera = Camera {
            pos: eye,
            yaw_deg: -90.0,
            pitch_deg: 8.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let mut pass = sky_prefix(&camera, &day, 12, 6000);
        pass.extend(mesh_to_dynamic(
            &compiler,
            &world,
            &terrain_sections(3, camera.pos, 72.0),
            camera.pos,
        ));
        let light = light_coords(0, 15);
        let main_state = HandRenderState {
            main_empty: false,
            ..Default::default()
        };
        let mut pose = held_item_pose(&main_state, false);
        if let Some(model) = compiler.models().model_by_id("block/grass_block") {
            model
                .display
                .get_transform("firstperson_righthand")
                .apply(false, &mut pose);
        }
        let mut hand =
            compiler.item_model_quads("block/grass_block", BlockKind::Grass, pose.last(), light);
        let off_state = HandRenderState {
            off_empty: false,
            ..Default::default()
        };
        let off_pose = held_item_pose(&off_state, true);
        hand.extend(compiler.generated_item_quads(
            "item/bucket",
            [1.0; 3],
            "firstperson_lefthand",
            true,
            off_pose,
            light,
        ));
        write_scene(&make_scene(
            "hand_scale",
            camera,
            &day,
            12,
            vec![(0, false, pass), (1, true, hand)],
        ));
    }
    // Cave light fixture: stone tunnel, block light
    // fading with distance, sky 0.
    {
        let mut blocks = HashMap::new();
        for x in 0..16 {
            for y in 60..68 {
                for z in 4..12 {
                    let tunnel = (62..65).contains(&y) && (7..10).contains(&z);
                    if !tunnel {
                        blocks.insert((x, y, z), state("stone"));
                    }
                }
            }
        }
        // Sand floor strip to show AO diagonal behaviour.
        for x in 0..16 {
            for z in 7..10 {
                blocks.insert((x, 61, z), state("sand"));
            }
        }
        let fixture = FixtureWorld {
            air: air.clone(),
            blocks,
            sky: 0,
            block_light: Box::new(|x, _, _| (14 - x).clamp(0, 15)),
        };
        let camera = Camera {
            pos: [1.5, 63.6, 8.5],
            yaw_deg: -90.0,
            pitch_deg: 4.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let pass = mesh_to_dynamic(&compiler, &fixture, &[(0, 4, 0), (0, 3, 0)], camera.pos);
        write_scene(&make_scene(
            "cave_light",
            camera,
            &day,
            12,
            vec![(0, false, pass)],
        ));
    }

    // I3 meadow/shore: real seed-42 world at spawn,
    // elevated noon view. The dump scans the meshed
    // area and asserts no short_grass/red_shrub/
    // brown_mushroom floats (OG canSurvive support
    // below) -- defect 4 host evidence.
    {
        let mut vegetation = 0usize;
        let mut floating = 0usize;
        for x in spawn.get_x() - 48..spawn.get_x() + 48 {
            for z in spawn.get_z() - 48..spawn.get_z() + 48 {
                for y in 0..160 {
                    let id = world.block_state(x, y, z).get_block_id();
                    // short_grass 140, red_shrub 144,
                    // brown_mushroom 215 (blocks.rs).
                    if matches!(id, 140 | 144 | 215) {
                        vegetation += 1;
                        let below = world.block_state(x, y - 1, z);
                        // Floating = no surface below at
                        // all (air/water/lava/leaves).
                        // Grass on sand can remain when a
                        // neighbouring chunk's disk_sand
                        // converts the ground after this
                        // chunk decorated: OG setBlock
                        // flag 2 sends no neighbour
                        // update, so OG leaves it too
                        // (stated quirk, counted below).
                        let supported = below.is_solid_render();
                        if !supported {
                            floating += 1;
                            eprintln!(
                                "floating vegetation id {id} at {x},{y},{z} below id {}",
                                below.get_block_id()
                            );
                        }
                    }
                }
            }
        }
        eprintln!("meadow scan vegetation {vegetation} floating {floating}");
        assert_eq!(floating, 0, "no floating vegetation");
        let camera = Camera {
            pos: [eye[0] - 18.0, eye[1] + 16.0, eye[2] - 18.0],
            yaw_deg: -45.0,
            pitch_deg: 28.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let mut pass = sky_prefix(&camera, &day, 12, 6000);
        pass.extend(mesh_to_dynamic(
            &compiler,
            &world,
            &terrain_sections(3, camera.pos, 96.0),
            camera.pos,
        ));
        write_scene(&make_scene(
            "meadow",
            camera,
            &day,
            12,
            vec![(0, false, pass)],
        ));
    }
    // I3 drops fixture: grass shore + sand + water,
    // short_grass only on grass_block, and dropped
    // item entities (sand/dirt/oak_log cubes at OG
    // 0.25 size + bob height) resting on the ground
    // -- defect 10 host evidence (not in inventory).
    {
        let mut blocks = HashMap::new();
        for x in 2..14 {
            for z in 4..12 {
                let name = if z < 7 {
                    "grass_block"
                } else if z < 9 {
                    "sand"
                } else {
                    "dirt"
                };
                blocks.insert((x, 63, z), state(name));
            }
        }
        for x in 2..14 {
            for z in 10..12 {
                blocks.insert((x, 64, z), state("water"));
            }
        }
        // Short grass on grass only (canSurvive);
        // none over the water or in the air.
        for (x, z) in [
            (3, 5),
            (5, 4),
            (6, 6),
            (8, 5),
            (10, 4),
            (12, 6),
            (4, 6),
            (11, 5),
        ] {
            blocks.insert((x, 64, z), state("short_grass"));
        }
        let fixture = FixtureWorld {
            air: air.clone(),
            blocks,
            sky: 15,
            block_light: Box::new(|_, _, _| 0),
        };
        let camera = Camera {
            pos: [8.0, 67.5, 0.5],
            yaw_deg: 0.0,
            pitch_deg: 24.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let mut pass = sky_prefix(&camera, &day, 12, 6000);
        pass.extend(mesh_to_dynamic(
            &compiler,
            &fixture,
            &[(0, 4, 0), (0, 3, 0)],
            camera.pos,
        ));
        // Item entities: 0.25 cubes, bob 0.1..0.2.
        let light = light_coords(0, 15);
        for (model, kind, pos, bob) in [
            (
                "block/sand",
                BlockKind::FallingSand,
                [5.5f32, 64.0, 7.5],
                0.12f32,
            ),
            ("block/dirt", BlockKind::Plain, [7.5, 64.0, 7.5], 0.18),
            (
                "block/oak_log",
                BlockKind::RotatedPillar,
                [9.5, 64.0, 6.5],
                0.10,
            ),
            (
                "block/grass_block",
                BlockKind::Grass,
                [6.5, 64.0, 5.5],
                0.15,
            ),
        ] {
            let pose = Mat4::translate(pos[0] - 0.125, pos[1] + bob, pos[2] - 0.125)
                .mul(Mat4::scale(0.25, 0.25, 0.25));
            pass.extend(compiler.item_model_quads(model, kind, pose, light));
        }
        write_scene(&make_scene(
            "drops",
            camera,
            &day,
            12,
            vec![(0, false, pass)],
        ));
    }
}
