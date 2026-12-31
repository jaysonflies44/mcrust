#![allow(clippy::doc_lazy_continuation)]
//! H host screenshot dump: real seed-42 world (radius 3)
//! + labelled synthetic fixtures (crack stages, biome
//! border, cave AO tunnel, falling sand shade) for
//! tools/h_shots.py. Host renders, not phone captures.
//! Order mirrors OG LevelRenderer: fog clear, sky disc,
//! terrain, sky occluder, celestial, shadow, hand.

use std::io::Write;
use std::path::{Path, PathBuf};

use mcrust::net::minecraft::client::camera::Camera;
use mcrust::net::minecraft::client::camera_type::CameraType;
use mcrust::net::minecraft::client::renderer::biome_colors::calculate_block_tint;
use mcrust::net::minecraft::client::renderer::block::block_model_lighter::should_flip_quad;
use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::chunk::chunk_section_layer::ChunkSectionLayer;
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::{
    MeshWorld, SectionCompiler,
};
use mcrust::net::minecraft::client::renderer::entity::player::avatar_renderer::{
    AvatarRenderState, AvatarRenderer,
};
use mcrust::net::minecraft::client::renderer::feature::shadow_feature_renderer::{
    shadow_quads, ShadowWorld,
};
use mcrust::net::minecraft::client::renderer::first_person_hands_and_items_renderer::{
    held_item_pose, HandRenderState,
};
use mcrust::net::minecraft::client::renderer::fog::fog_renderer::FogRenderer;
use mcrust::net::minecraft::client::renderer::level_renderer::crumbling_quads;
use mcrust::net::minecraft::client::renderer::lightmap_render_state_extractor::LightmapRenderStateExtractor;
use mcrust::net::minecraft::client::renderer::sky_renderer::{
    sky_disc_quads, sky_occluder_quads, sky_quads,
};
use mcrust::net::minecraft::client::renderer::state::lightmap_render_state::LightmapRenderState;
use mcrust::net::minecraft::world::entity::entity::CollisionWorld;
use mcrust::net::minecraft::world::level::block::block::BlockKind;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};
use mcrust::platform::day_cycle::{DayCycle, DayState};
use mcrust::platform::png::decode_png;
use mcrust::platform::render_math::{light_coords, BlendMode, DynamicQuad, DynamicVertex};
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
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/h-shots");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("mcrust-h-{}.bin", scene.name));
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

fn terrain_quads(
    world: &PlayableWorld,
    compiler: &SectionCompiler,
    radius: i32,
    camera_pos: [f32; 3],
) -> Vec<DynamicQuad> {
    let mut opaque = Vec::new();
    let mut translucent = Vec::new();
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            for sy in 2..8 {
                let section_center = [
                    ((world.center_chunk.x() + dx) * 16 + 8) as f32,
                    (sy * 16 + 8) as f32,
                    ((world.center_chunk.z() + dz) * 16 + 8) as f32,
                ];
                let dist_sq = (section_center[0] - camera_pos[0]).powi(2)
                    + (section_center[2] - camera_pos[2]).powi(2);
                if dist_sq > 72.0 * 72.0 {
                    continue;
                }
                let mesh = compiler.compile_section(
                    world,
                    world.center_chunk.x() + dx,
                    sy,
                    world.center_chunk.z() + dz,
                );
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
        }
    }
    // Back-to-front translucent (renderer sorts sections).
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

struct ShadowAdapter<'a>(&'a PlayableWorld);
impl ShadowWorld for ShadowAdapter<'_> {
    fn is_full_cube(&self, x: i32, y: i32, z: i32) -> bool {
        self.0.is_solid(x, y, z)
    }
    fn raw_brightness(&self, x: i32, y: i32, z: i32) -> i32 {
        self.0.sky_light(x, y, z).max(self.0.block_light(x, y, z))
    }
}

fn held_quads(
    compiler: &SectionCompiler,
    model_id: &str,
    kind: BlockKind,
    context: &str,
    left: bool,
    mut pose: mcrust::platform::render_math::PoseStack,
    light: [f32; 2],
) -> Vec<DynamicQuad> {
    if let Some(model) = compiler.models().model_by_id(model_id) {
        model.display.get_transform(context).apply(left, &mut pose);
    }
    compiler.item_model_quads(model_id, kind, pose.last(), light)
}

fn quad(texture: &str, corners: [[f32; 3]; 4], color: [f32; 4], light: [f32; 2]) -> DynamicQuad {
    let uvs = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
    let vertices = std::array::from_fn(|i| DynamicVertex::new(corners[i], uvs[i], color, light));
    let mut q = DynamicQuad::new(texture, vertices);
    q.cull = false;
    q
}

/// Cube faces (top, north, south, west, east) at min+size
/// with directional shade, for synthetic fixtures.
fn cube_quads(
    texture: &str,
    min: [f32; 3],
    size: f32,
    tint: [f32; 3],
    light: [f32; 2],
) -> Vec<DynamicQuad> {
    let (x0, y0, z0) = (min[0], min[1], min[2]);
    let (x1, y1, z1) = (x0 + size, y0 + size, z0 + size);
    let faces: [([[f32; 3]; 4], f32); 5] = [
        (
            [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
            1.0,
        ),
        (
            [[x1, y1, z0], [x1, y0, z0], [x0, y0, z0], [x0, y1, z0]],
            0.8,
        ),
        (
            [[x0, y1, z1], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1]],
            0.8,
        ),
        (
            [[x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1]],
            0.6,
        ),
        (
            [[x1, y1, z1], [x1, y0, z1], [x1, y0, z0], [x1, y1, z0]],
            0.6,
        ),
    ];
    faces
        .iter()
        .map(|(corners, shade)| {
            quad(
                texture,
                *corners,
                [tint[0] * shade, tint[1] * shade, tint[2] * shade, 1.0],
                light,
            )
        })
        .collect()
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let jar = root.join("research/original/client.jar");
    let dest = root.join("target/h-shot-data");
    let jar_bytes = std::fs::read(&jar).expect("research JAR present");
    extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    let world = PlayableWorld::build(&dest, 42, 3).unwrap();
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
    let light = light_coords(
        world.block_light(spawn.get_x(), spawn.get_y() + 1, spawn.get_z()),
        world.sky_light(spawn.get_x(), spawn.get_y() + 1, spawn.get_z()),
    );
    eprintln!("spawn {spawn:?} eye {eye:?}");

    let make_scene = |name: &'static str,
                      camera: Camera,
                      day: &DayState,
                      passes: Vec<(u8, bool, Vec<DynamicQuad>)>|
     -> Scene {
        let fog_renderer = FogRenderer::new();
        let fog = fog_renderer.compute_fog(3, 32, day, camera.forward());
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

    // World pass builder: disc, terrain, occluder, celestial.
    let world_pass = |camera: &Camera, day: &DayState, game_time: i64| -> Vec<DynamicQuad> {
        let fog_renderer = FogRenderer::new();
        let fog = fog_renderer.compute_fog(3, 32, day, camera.forward());
        let fog_rgb = [fog.color[0], fog.color[1], fog.color[2]];
        let mut pass = sky_disc_quads(
            camera.pos,
            fog_renderer.atmospheric.sky_color(day),
            fog_rgb,
            fog.sky_end,
        );
        pass.extend(terrain_quads(&world, &compiler, 3, camera.pos));
        pass.extend(sky_occluder_quads(camera.pos, fog_rgb));
        pass.extend(sky_quads(camera.pos, day, game_time));
        pass
    };

    // Sky: noon sun overhead, looking up east.
    {
        let day = day_cycle.state_at(6000);
        let camera = Camera {
            pos: [eye[0], eye[1] + 10.0, eye[2]],
            yaw_deg: -90.0,
            pitch_deg: -70.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let pass = world_pass(&camera, &day, 6000);
        write_scene(&make_scene("sky", camera, &day, vec![(0, false, pass)]));
    }
    // Fog horizon: noon, looking east across loaded area.
    {
        let day = day_cycle.state_at(6000);
        let camera = Camera {
            pos: [eye[0], eye[1] + 8.0, eye[2]],
            yaw_deg: -90.0,
            pitch_deg: 4.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let pass = world_pass(&camera, &day, 6000);
        write_scene(&make_scene("fog", camera, &day, vec![(0, false, pass)]));
    }
    // Night: stars + moon.
    {
        let day = day_cycle.state_at(18000);
        let camera = Camera {
            pos: [eye[0], eye[1] + 10.0, eye[2]],
            yaw_deg: -90.0,
            pitch_deg: -70.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let pass = world_pass(&camera, &day, 18000);
        write_scene(&make_scene("night", camera, &day, vec![(0, false, pass)]));
    }
    // Water: river east of spawn (g9 scene camera).
    {
        let day = day_cycle.state_at(6000);
        let camera = Camera {
            pos: [-40.0, 82.0, 0.5],
            yaw_deg: -90.0,
            pitch_deg: 28.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let pass = world_pass(&camera, &day, 6000);
        write_scene(&make_scene("water", camera, &day, vec![(0, false, pass)]));
    }
    // Hand: held oak leaves (constant tint) over world.
    {
        let day = day_cycle.state_at(6000);
        let camera = Camera {
            pos: eye,
            yaw_deg: -90.0,
            pitch_deg: 8.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let pass = world_pass(&camera, &day, 6000);
        let state = HandRenderState {
            main_empty: false,
            ..Default::default()
        };
        let pose = held_item_pose(&state, false);
        let hand = held_quads(
            &compiler,
            "block/oak_leaves",
            BlockKind::Leaves,
            "firstperson_righthand",
            false,
            pose,
            light,
        );
        write_scene(&make_scene(
            "hand",
            camera,
            &day,
            vec![(0, false, pass), (1, true, hand)],
        ));
    }
    // Shadow third person + first person looking down.
    {
        let day = day_cycle.state_at(6000);
        // Find a flat 5x5 surface near spawn so the blob
        // shadow is visible on block tops around the feet.
        let surface_y = |x: i32, z: i32| -> i32 {
            (32..110)
                .rev()
                .find(|&y| world.is_solid(x, y, z))
                .unwrap_or(63)
        };
        let mut flat = (spawn.get_x(), spawn.get_y() - 1, spawn.get_z());
        'search: for radius in 0..28 {
            for dx in -radius..=radius {
                for dz in -radius..=radius {
                    let (x, z) = (spawn.get_x() + dx, spawn.get_z() + dz);
                    let y = surface_y(x, z);
                    let ok = (-2..=2).all(|ox| {
                        (-2..=2).all(|oz| {
                            surface_y(x + ox, z + oz) == y
                                && world.block_state(x + ox, y + 1, z + oz).is_air()
                                && world.block_state(x + ox, y + 2, z + oz).is_air()
                        })
                    });
                    if ok {
                        flat = (x, y, z);
                        break 'search;
                    }
                }
            }
        }
        eprintln!("shadow flat spot {flat:?}");
        let player_pos = [
            flat.0 as f32 + 0.5,
            flat.1 as f32 + 1.0,
            flat.2 as f32 + 0.5,
        ];
        let player_eye = [player_pos[0], player_pos[1] + 1.62, player_pos[2]];
        let mut avatar = AvatarRenderer::new(false);
        let avatar_state = AvatarRenderState {
            position: player_pos,
            body_rot_deg: -90.0,
            age_in_ticks: 100.0,
            main_hand_empty: false,
            ..Default::default()
        };
        let mut player_quads = Vec::new();
        let _ = avatar.render_quads(&avatar_state, light, &mut player_quads);
        let camera = Camera::detached(
            player_eye,
            -90.0,
            28.0,
            70.0,
            CameraType::ThirdPersonBack,
            5.0,
        );
        let mut pass = world_pass(&camera, &day, 6000);
        pass.extend(shadow_quads(
            &ShadowAdapter(&world),
            player_pos,
            camera.pos,
            0.5,
            1.0,
        ));
        pass.extend(player_quads);
        write_scene(&make_scene(
            "shadow_tp",
            camera,
            &day,
            vec![(0, false, pass)],
        ));

        // FP looking down: no shadow (LevelExtractor gate).
        let camera = Camera {
            pos: eye,
            yaw_deg: -90.0,
            pitch_deg: 75.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let pass = world_pass(&camera, &day, 6000);
        let state = HandRenderState {
            main_empty: false,
            ..Default::default()
        };
        let pose = held_item_pose(&state, false);
        let hand = held_quads(
            &compiler,
            "block/oak_leaves",
            BlockKind::Leaves,
            "firstperson_righthand",
            false,
            pose,
            light,
        );
        write_scene(&make_scene(
            "shadow_fp",
            camera,
            &day,
            vec![(0, false, pass), (1, true, hand)],
        ));
    }
    // Synthetic fixtures on a plain backdrop. Camera at
    // origin looking south (+Z, yaw 0), pitch 0.
    let fixture_camera = Camera {
        pos: [0.0, 1.6, -4.0],
        yaw_deg: 0.0,
        pitch_deg: 8.0,
        fov_deg: 70.0,
        ..Default::default()
    };
    let day = day_cycle.state_at(6000);
    // Crack stages 2/5/8 on stone cubes.
    {
        let mut pass = Vec::new();
        for (i, stage) in [2, 5, 8].iter().enumerate() {
            let x = 2 - i as i32 * 2;
            pass.extend(cube_quads(
                "block/stone",
                [x as f32 - 0.5, 0.5, 0.0],
                1.0,
                [1.0; 3],
                light_coords(0, 15),
            ));
            pass.extend(
                crumbling_quads((x, 0, 0), *stage, light_coords(0, 15))
                    .into_iter()
                    .map(|mut q| {
                        // Crumbling cube is at block (x,0,0);
                        // shift to the fixture cube position.
                        for v in &mut q.vertices {
                            v.pos[0] -= 0.5;
                            v.pos[1] += 0.5;
                        }
                        q
                    }),
            );
        }
        write_scene(&make_scene(
            "crack",
            fixture_camera,
            &day,
            vec![(0, false, pass)],
        ));
    }
    // Biome border: grass tops, blend radius 2 (near row)
    // vs radius 0 hard step (far row), red/green
    // resolver fixture labelled synthetic.
    {
        let mut pass = Vec::new();
        let at = |x: i32, _y: i32, _z: i32| {
            if x < 0 {
                [0.75, 0.35, 0.2]
            } else {
                [0.3, 0.75, 0.25]
            }
        };
        for row in 0..2 {
            let radius = if row == 0 { 2 } else { 0 };
            for x in -6..6 {
                let tint = calculate_block_tint(radius, [x, 64, 0], &at);
                let z = row as f32 * 1.6;
                pass.push(quad(
                    "block/grass_block_top",
                    [
                        [x as f32, 0.8, z],
                        [x as f32, 0.8, z + 1.0],
                        [x as f32 + 1.0, 0.8, z + 1.0],
                        [x as f32 + 1.0, 0.8, z],
                    ],
                    [tint[0], tint[1], tint[2], 1.0],
                    light_coords(0, 15),
                ));
            }
        }
        let camera = Camera {
            pos: [0.0, 4.5, -5.0],
            yaw_deg: 0.0,
            pitch_deg: 38.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        write_scene(&make_scene(
            "biome_border",
            camera,
            &day,
            vec![(0, false, pass)],
        ));
    }
    // Cave AO tunnel fixture: stone floor/walls with
    // per-vertex AO brightness + cave light (sky 0,
    // block gradient), quad diagonal flipped by
    // should_flip_quad so no bright triangle seam.
    {
        let mut pass = Vec::new();
        let cave_light = |block: i32| light_coords(block, 0);
        for i in 0..6 {
            let z = i as f32;
            let fade = 1.0 - i as f32 * 0.13;
            // Floor quad, AO darker at far corners.
            let brightness = [0.95 * fade, 0.45 * fade, 0.95 * fade, 0.45 * fade];
            let lights = [
                mcrust::net::minecraft::util::light_coords_util::smooth_pack(200, 0),
                mcrust::net::minecraft::util::light_coords_util::smooth_pack(60, 0),
                mcrust::net::minecraft::util::light_coords_util::smooth_pack(200, 0),
                mcrust::net::minecraft::util::light_coords_util::smooth_pack(60, 0),
            ];
            let mut corners = [
                [-1.5, 0.0, z],
                [-1.5, 0.0, z + 1.0],
                [1.5, 0.0, z + 1.0],
                [1.5, 0.0, z],
            ];
            let mut colors: [[f32; 4]; 4] =
                std::array::from_fn(|v| [brightness[v], brightness[v], brightness[v], 1.0]);
            let mut vlights = [cave_light(12), cave_light(4), cave_light(12), cave_light(4)];
            if should_flip_quad(brightness, lights) {
                corners.rotate_left(1);
                colors.rotate_left(1);
                vlights.rotate_left(1);
            }
            let uvs = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
            let vertices = std::array::from_fn(|v| {
                DynamicVertex::new(corners[v], uvs[v], colors[v], vlights[v])
            });
            pass.push(DynamicQuad::new("block/stone", vertices));
            // Walls + ceiling, dark cave light.
            for side in [-1.5f32, 1.5] {
                pass.push(quad(
                    "block/stone",
                    [
                        [side, 2.6, z],
                        [side, 0.0, z],
                        [side, 0.0, z + 1.0],
                        [side, 2.6, z + 1.0],
                    ],
                    [0.6 * fade, 0.6 * fade, 0.6 * fade, 1.0],
                    cave_light(6),
                ));
            }
            pass.push(quad(
                "block/stone",
                [
                    [-1.5, 2.6, z + 1.0],
                    [-1.5, 2.6, z],
                    [1.5, 2.6, z],
                    [1.5, 2.6, z + 1.0],
                ],
                [0.5 * fade, 0.5 * fade, 0.5 * fade, 1.0],
                cave_light(3),
            ));
        }
        let camera = Camera {
            pos: [0.0, 1.6, -2.5],
            yaw_deg: 0.0,
            pitch_deg: 6.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        write_scene(&make_scene("cave", camera, &day, vec![(0, false, pass)]));
    }
    // Falling sand: day light vs cave light cubes.
    {
        let mut pass = Vec::new();
        pass.extend(cube_quads(
            "block/sand",
            [0.8, 0.6, 0.0],
            0.98,
            [1.0; 3],
            light_coords(0, 15),
        ));
        pass.extend(cube_quads(
            "block/sand",
            [-1.8, 0.6, 0.0],
            0.98,
            [1.0; 3],
            light_coords(2, 0),
        ));
        write_scene(&make_scene(
            "falling_sand",
            fixture_camera,
            &day,
            vec![(0, false, pass)],
        ));
    }
}
