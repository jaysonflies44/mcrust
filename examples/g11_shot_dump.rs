//! G11 host screenshot dump: real seed-42 world at render
//! radius 3, real SectionCompiler meshes (AO on/off),
//! avatar/hand/shadow/sky quads from the G7 systems, fog +
//! lightmap state from the OG-traced modules. Binary quad
//! dump per scene for tools/g11_shots.py (host software
//! rasterizer). Textures stay in the extracted cache under
//! /tmp; nothing proprietary enters the repo. These are
//! host renders, not phone captures.

use std::io::Write;
use std::path::{Path, PathBuf};

use mcrust::net::minecraft::client::camera::{Camera, CameraAnimState};
use mcrust::net::minecraft::client::camera_type::CameraType;
use mcrust::net::minecraft::client::entity::client_avatar_state::ClientAvatarState;
use mcrust::net::minecraft::client::player::abstract_client_player::field_of_view_modifier;
use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::client::renderer::chunk::chunk_section_layer::ChunkSectionLayer;
use mcrust::net::minecraft::client::renderer::chunk::section_compiler::{
    MeshWorld, SectionCompiler,
};
use mcrust::net::minecraft::client::renderer::entity::layers::item_in_hand_layer::item_in_hand_pose;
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
use mcrust::net::minecraft::client::renderer::game_renderer::bob_matrix;
use mcrust::net::minecraft::client::renderer::lightmap_render_state_extractor::LightmapRenderStateExtractor;
use mcrust::net::minecraft::client::renderer::sky_renderer::sky_quads;
use mcrust::net::minecraft::client::renderer::state::lightmap_render_state::LightmapRenderState;
use mcrust::net::minecraft::world::entity::entity::CollisionWorld;
use mcrust::net::minecraft::world::level::block::block::BlockKind;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};
use mcrust::platform::day_cycle::DayCycle;
use mcrust::platform::png::decode_png;
use mcrust::platform::render_math::{light_coords, DynamicQuad, DynamicVertex};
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
    fog: [f32; 4], // env start/end, render start/end
    lightmap: LightmapRenderState,
    gamma: f32,
    /// (pass, clear_depth, quads); pass 0 world, 1 hand.
    passes: Vec<(u8, bool, Vec<DynamicQuad>)>,
    /// G11 bob stack (GameRenderer bobHurt+bobView),
    /// column-major 16 floats appended to the header.
    bob: [f32; 16],
}

fn write_scene(scene: &Scene) {
    let path = format!("/tmp/mcrust-g11-{}.bin", scene.name);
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
    header.extend_from_slice(&scene.bob);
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
            out.write_all(&[flags]).unwrap();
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
    eprintln!("scene {} quads {total} -> {path}", scene.name);
}

fn terrain_quads(
    world: &PlayableWorld,
    compiler: &SectionCompiler,
    radius: i32,
    y_range: std::ops::Range<i32>,
) -> Vec<DynamicQuad> {
    let mut out = Vec::new();
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            for sy in y_range.clone() {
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
                        }
                        ChunkSectionLayer::Translucent => {
                            dq.blend = true;
                            dq.depth_write = false;
                        }
                    }
                    out.push(dq);
                }
            }
        }
    }
    out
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

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let jar = root.join("research/original/client.jar");
    let dest = PathBuf::from("/tmp/mcrust-g11-shot-data");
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

    let day_text = std::fs::read_to_string(dest.join("data/minecraft/timeline/day.json")).unwrap();
    let day_cycle = DayCycle::from_json(&day_text).unwrap();
    let game_time = 6000i64;
    let day = day_cycle.state_at(game_time);
    let fog_renderer = FogRenderer::new();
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
    eprintln!("spawn {spawn:?} eye {eye:?} light {light:?}");

    let make_scene = |name: &'static str,
                      camera: Camera,
                      bob: [f32; 16],
                      passes: Vec<(u8, bool, Vec<DynamicQuad>)>|
     -> Scene {
        let fog = fog_renderer.compute_fog(3, 32, &day, camera.forward());
        let mut extractor = LightmapRenderStateExtractor::new();
        let mut lightmap = LightmapRenderState::default();
        extractor.extract(&mut lightmap, &day, 0.5);
        Scene {
            name,
            camera,
            sky: fog_renderer.atmospheric.sky_color(&day),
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
            bob,
        }
    };

    let terrain = terrain_quads(&world, &compiler, 3, -4..20);
    eprintln!("terrain quads {}", terrain.len());

    // Elevated flat viewpoint east of spawn (same fixture
    // search as G7 third-person scene).
    let (mut best_x, mut best_y) = (spawn.get_x(), spawn.get_y());
    for dx in [8, 12, 16, 20, 24] {
        let x = spawn.get_x() + dx;
        for y in (40..120).rev() {
            if world.is_solid(x, y, spawn.get_z()) {
                if y + 1 > best_y {
                    best_y = y + 1;
                    best_x = x;
                }
                break;
            }
        }
    }
    let player_pos = [best_x as f32 + 0.5, best_y as f32, eye[2]];
    let eye = [player_pos[0], player_pos[1] + 1.62, player_pos[2]];
    eprintln!("player at {player_pos:?}");

    // G11 bob state driven through the real state machine:
    // 30 ticks at walk tBob 0.1 saturates bob at the cap;
    // walkDist advances horizontal*0.6 per tick. Two
    // opposite phases of the walk cycle.
    let bob_at_phase = |target_walk: f32| -> [f32; 16] {
        let mut state = ClientAvatarState::new();
        for _ in 0..30 {
            state.tick(
                mcrust::net::minecraft::world::phys::vec3::Vec3::ZERO,
                mcrust::net::minecraft::world::phys::vec3::Vec3::ZERO,
            );
            state.update_bob(0.1);
            state.add_walk_distance(0.215 * 0.6);
        }
        // Advance to the requested phase (walkDist mod 2:
        // sin(walk*pi) period 2).
        let cur = state.walk_dist() % 2.0;
        let mut add = target_walk - cur;
        if add < 0.0 {
            add += 2.0;
        }
        state.tick(
            mcrust::net::minecraft::world::phys::vec3::Vec3::ZERO,
            mcrust::net::minecraft::world::phys::vec3::Vec3::ZERO,
        );
        state.add_walk_distance(add);
        eprintln!(
            "bob phase walk={} bob={}",
            state.get_backwards_interpolated_walk_distance(0.0),
            state.get_interpolated_bob(0.0)
        );
        bob_matrix(
            true,
            state.get_backwards_interpolated_walk_distance(0.0),
            state.get_interpolated_bob(0.0),
            false,
            0.0,
            -1.0,
            10,
            0.0,
            1.0,
        )
        .0
    };

    let hand_quads = |attack: f32| -> Vec<DynamicQuad> {
        let state = HandRenderState {
            attack,
            main_empty: false,
            ..Default::default()
        };
        let pose = held_item_pose(&state, false);
        held_quads(
            &compiler,
            "block/oak_log",
            BlockKind::RotatedPillar,
            "firstperson_righthand",
            false,
            pose,
            light,
        )
    };

    // Walking bob frame sequence: opposite phases, same
    // viewpoint/FOV; world + hand both bob (OG applies
    // bobHurt/bobView to projection and hand pose).
    for (name, phase) in [("walk_bob_a", 0.5f32), ("walk_bob_b", 1.5f32)] {
        let camera = Camera {
            pos: eye,
            yaw_deg: -90.0,
            pitch_deg: 8.0,
            fov_deg: 70.0,
            ..Default::default()
        };
        let mut world_pass = terrain.clone();
        world_pass.extend(sky_quads(camera.pos, &day, game_time));
        write_scene(&make_scene(
            name,
            camera,
            bob_at_phase(phase),
            vec![(0, false, world_pass), (1, true, hand_quads(0.0))],
        ));
    }

    // Sprint FOV: modifier through the real formula +
    // CameraAnimState smoothing (20 ticks converged),
    // options FOV 70 -> ~80.5.
    let mut cam_anim = CameraAnimState::new(1.62);
    let sprint_target = field_of_view_modifier(false, 0.13, 0.1, true, 1.0, None, false);
    for _ in 0..20 {
        cam_anim.tick(1.62, sprint_target);
    }
    let sprint_fov = cam_anim.calculate_fov(0.0, 70, 1.0, None, false);
    eprintln!("sprint target {sprint_target} fov {sprint_fov}");
    let camera = Camera {
        pos: eye,
        yaw_deg: -90.0,
        pitch_deg: 8.0,
        fov_deg: sprint_fov,
        ..Default::default()
    };
    let mut world_pass = terrain.clone();
    world_pass.extend(sky_quads(camera.pos, &day, game_time));
    write_scene(&make_scene(
        "sprint_fov",
        camera,
        bob_at_phase(0.5),
        vec![(0, false, world_pass), (1, true, hand_quads(0.0))],
    ));

    // Sneak: third-person crouch pose (eye would be 1.27;
    // detached camera at crouch eye height).
    let mut avatar = AvatarRenderer::new(false);
    let sneak_state = AvatarRenderState {
        position: player_pos,
        body_rot_deg: -90.0,
        head_yaw_deg: 0.0,
        head_pitch_deg: 0.0,
        walk_pos: 0.0,
        walk_speed: 0.0,
        crouching: true,
        age_in_ticks: 100.0,
        main_hand_empty: false,
        ..Default::default()
    };
    let mut player_quads = Vec::new();
    let entity_pose = avatar.render_quads(&sneak_state, light, &mut player_quads);
    let item_pose = item_in_hand_pose(&mut avatar.model, &entity_pose, false);
    let held = held_quads(
        &compiler,
        "block/oak_log",
        BlockKind::RotatedPillar,
        "thirdperson_righthand",
        false,
        item_pose,
        light,
    );
    let sneak_eye = [player_pos[0], player_pos[1] + 1.27, player_pos[2]];
    let camera = Camera::detached(
        sneak_eye,
        -90.0,
        10.0,
        70.0,
        CameraType::ThirdPersonBack,
        4.0,
    );
    let shadow = shadow_quads(&ShadowAdapter(&world), player_pos, camera.pos, 0.5, 1.0);
    let mut pass = terrain.clone();
    pass.extend(sky_quads(camera.pos, &day, game_time));
    pass.extend(shadow);
    pass.extend(player_quads);
    pass.extend(held);
    write_scene(&make_scene(
        "sneak",
        camera,
        mcrust::platform::render_math::Mat4::IDENTITY.0,
        vec![(0, false, pass)],
    ));

    // Swing mid: attack animation 0.5 (tick 3 of 6),
    // first-person held oak log mid-WHACK.
    let camera = Camera {
        pos: eye,
        yaw_deg: -90.0,
        pitch_deg: 8.0,
        fov_deg: 70.0,
        ..Default::default()
    };
    let mut world_pass = terrain.clone();
    world_pass.extend(sky_quads(camera.pos, &day, game_time));
    write_scene(&make_scene(
        "swing_mid",
        camera,
        mcrust::platform::render_math::Mat4::IDENTITY.0,
        vec![(0, false, world_pass), (1, true, hand_quads(0.5))],
    ));
}
