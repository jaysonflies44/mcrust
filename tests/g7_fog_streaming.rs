//! G7 fog + chunk streaming tests (OG-traced values;
//! tools/evidence_g7.py pins JAR/shader facts).

use mcrust::net::minecraft::client::options::{OptValue, Options, RENDER_DISTANCE_CAP};
use mcrust::net::minecraft::client::renderer::fog::fog_renderer::{
    apply_fog, cylindrical_distance, linear_fog_value, spherical_distance, total_fog_value,
    FogRenderer,
};
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::extract_client_data;
use mcrust::platform::day_cycle::DayState;
use mcrust::platform::world::{
    PlayableWorld, STREAM_MAX_LOADS_PER_FRAME, STREAM_MAX_MESHES_PER_FRAME,
    STREAM_MAX_UNLOADS_PER_FRAME,
};
use std::path::PathBuf;

fn day_state() -> DayState {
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

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

#[test]
fn fog_start_end_vs_render_distance() {
    let renderer = FogRenderer::new();
    // Radius 2: blocks 32, span clamp(3.2,4,64)=4.
    let fog = renderer.compute_fog(2, 32, &day_state(), [0.0, 0.0, 1.0]);
    assert_eq!(fog.render_distance_start, 28.0);
    assert_eq!(fog.render_distance_end, 32.0);
    assert_eq!(fog.environmental_start, 0.0);
    assert_eq!(fog.environmental_end, 1024.0);
    assert_eq!(fog.sky_end, 32.0);
    assert_eq!(fog.cloud_end, 512.0);
    // Radius 3 (G96 cap): blocks 48, span 4.8.
    let fog = renderer.compute_fog(3, 32, &day_state(), [0.0, 0.0, 1.0]);
    assert!(approx(fog.render_distance_start, 43.2));
    assert_eq!(fog.render_distance_end, 48.0);
    assert_eq!(fog.sky_end, 48.0);
    // Larger OG distances still follow the formula.
    let fog = renderer.compute_fog(12, 32, &day_state(), [0.0, 0.0, 1.0]);
    assert!(approx(fog.render_distance_start, 172.8));
    assert_eq!(fog.render_distance_end, 192.0);
    assert_eq!(fog.sky_end, 192.0);
    let fog = renderer.compute_fog(32, 128, &day_state(), [0.0, 0.0, 1.0]);
    assert_eq!(fog.render_distance_start, 512.0 - 51.2);
    assert_eq!(fog.sky_end, 512.0);
    assert_eq!(fog.cloud_end, 2048.0);
}

#[test]
fn fog_colour_plains_day_and_night() {
    let renderer = FogRenderer::new();
    let fog = renderer.compute_fog(3, 32, &day_state(), [0.0, 0.0, 1.0]);
    // srgbLerp fog #c0d8ff -> sky #78a7ff by
    // 1-pow(clampedLerp(3/32,0.25,1),0.25).
    let mix = 1.0f32 - 0.3203125f32.powf(0.25);
    let expected = [
        0xC0 as f32 / 255.0 + (0x78 as f32 / 255.0 - 0xC0 as f32 / 255.0) * mix,
        0xD8 as f32 / 255.0 + (0xA7 as f32 / 255.0 - 0xD8 as f32 / 255.0) * mix,
        1.0,
        1.0,
    ];
    for i in 0..4 {
        assert!(approx(fog.color[i], expected[i]), "{fog:?} vs {expected:?}");
    }
    let sky = renderer.atmospheric.sky_color(&day_state());
    assert_eq!(sky, [0x78 as f32 / 255.0, 0xA7 as f32 / 255.0, 1.0]);
    // Night multipliers darken both.
    let mut night = day_state();
    night.fog_color_multiplier = [
        0x0F as f32 / 255.0,
        0x0F as f32 / 255.0,
        0x16 as f32 / 255.0,
    ];
    night.sky_color_multiplier = [0.0; 3];
    let fog = renderer.compute_fog(3, 32, &night, [0.0, 0.0, 1.0]);
    assert!(fog.color[0] < 0.05 && fog.color[2] < 0.1, "{fog:?}");
    assert_eq!(renderer.atmospheric.sky_color(&night), [0.0; 3]);
}

#[test]
fn fog_shape_environmental_vs_render() {
    assert_eq!(linear_fog_value(10.0, 20.0, 40.0), 0.0);
    assert_eq!(linear_fog_value(30.0, 20.0, 40.0), 0.5);
    assert_eq!(linear_fog_value(50.0, 20.0, 40.0), 1.0);
    assert!(approx(spherical_distance([3.0, 4.0, 0.0]), 5.0));
    // Cylindrical: max(horizontal length, |y|).
    assert!(approx(cylindrical_distance([3.0, 4.0, 4.0]), 5.0));
    assert!(approx(cylindrical_distance([0.0, -7.0, 0.0]), 7.0));
    let renderer = FogRenderer::new();
    let fog = renderer.compute_fog(3, 32, &day_state(), [0.0, 0.0, 1.0]);
    // Loaded edge at 48 blocks is fully fogged.
    assert_eq!(total_fog_value(&fog, [48.0, 0.0, 0.0]), 1.0);
    assert_eq!(total_fog_value(&fog, [0.0, 48.0, 0.0]), 1.0);
    assert_eq!(total_fog_value(&fog, [10.0, 0.0, 0.0]), 10.0 / 1024.0);
    let out = apply_fog([0.0, 0.0, 0.0, 0.5], &fog, [48.0, 0.0, 0.0]);
    assert!(approx(out[0], fog.color[0]) && out[3] == 0.5);
}

#[test]
fn render_distance_option_cap_and_camera_cycle() {
    let mut options = Options::new();
    assert_eq!(options.render_distance(), 12);
    // I2: OG getEffectiveRenderDistance is the option
    // value (IntRange 2..=32); no cap-3 guard.
    assert_eq!(options.effective_render_distance(), 12);
    assert_eq!(RENDER_DISTANCE_CAP, 32);
    options.set("renderDistance", OptValue::Int(2));
    assert_eq!(options.effective_render_distance(), 2);
    options.set("renderDistance", OptValue::Int(32));
    assert_eq!(options.render_distance(), 32);
    assert_eq!(options.effective_render_distance(), 32);
    assert!(options.ambient_occlusion());
    assert!(options.entity_shadows());
    use mcrust::net::minecraft::client::camera_type::CameraType;
    assert_eq!(options.get_camera_type(), CameraType::FirstPerson);
    assert_eq!(options.cycle_camera_type(), CameraType::ThirdPersonBack);
    assert_eq!(options.cycle_camera_type(), CameraType::ThirdPersonFront);
    assert_eq!(options.cycle_camera_type(), CameraType::FirstPerson);
    assert_eq!(STREAM_MAX_LOADS_PER_FRAME, 4);
    assert_eq!(STREAM_MAX_MESHES_PER_FRAME, 4);
    assert_eq!(STREAM_MAX_UNLOADS_PER_FRAME, 4);
}

fn extracted_data() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let jar = root.join("research/original/client.jar");
    let dest = std::env::temp_dir().join("mcrust-g7-test-data");
    let bytes = std::fs::read(&jar).expect("research JAR present");
    extract_client_data(&bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    dest
}

#[test]
fn chunk_streaming_budget_unload_and_edit_retention() {
    let data = extracted_data();
    let mut world = PlayableWorld::build(&data, 42, 2).unwrap();
    let center = world.center_chunk;
    assert_eq!(world.loaded_chunk_count(), 25);
    world.set_stream_radius(3);
    // Budget: at most STREAM_MAX_LOADS_PER_FRAME per tick
    // until 7x7 (Android additionally time-budgets).
    let mut loads = 0;
    for _ in 0..30 {
        let report = world
            .stream_tick(
                center,
                STREAM_MAX_LOADS_PER_FRAME,
                STREAM_MAX_UNLOADS_PER_FRAME,
            )
            .unwrap();
        assert!(report.loaded.len() <= STREAM_MAX_LOADS_PER_FRAME);
        loads += report.loaded.len();
        if world.loaded_chunk_count() == 49 {
            break;
        }
    }
    assert_eq!(world.loaded_chunk_count(), 49);
    assert_eq!(loads, 24);
    // Move centre far east: budgeted unload + load, no wall.
    let far = ChunkPos::new(center.x() + 10, center.z());
    let report = world.stream_tick(far, 1, 4).unwrap();
    assert_eq!(report.unloaded.len(), 4);
    assert_eq!(report.loaded.len(), 1);
    assert!(world.has_chunk(far));
    // Edit a loaded chunk, unload it, retained, reload keeps edit.
    use mcrust::net::minecraft::client::multiplayer::multi_player_game_mode::InteractionWorld;
    use mcrust::net::minecraft::core::block_pos::BlockPos;
    let pos = BlockPos::new(far.x() * 16 + 8, 200, far.z() * 16 + 8);
    let stone = world
        .registries
        .block_by_name("stone")
        .unwrap()
        .default_block_state();
    assert!(world.set_block_state(pos, stone.clone()));
    assert!(world.is_edited(far));
    assert!(world.unload_chunk(far));
    assert!(!world.has_chunk(far));
    assert!(world.retained_edited_chunks().contains_key(&far));
    assert!(world.load_chunk(far).unwrap());
    assert_eq!(
        world.block_state(pos.get_x(), pos.get_y(), pos.get_z()),
        stone
    );
    // Unloaded space is air (no invisible wall in collision).
    use mcrust::net::minecraft::world::entity::entity::CollisionWorld;
    assert!(!world.is_solid((far.x() + 20) * 16, 100, far.z() * 16));
    assert!(!world.has_chunk_at((far.x() + 20) * 16, far.z() * 16));
}
