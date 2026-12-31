//! G7 lighting tests: smooth AO, lightmap, day cycle, sky.

use mcrust::net::minecraft::client::renderer::block::block_model_lighter::{
    adjacency_corners, ambient_vertex_remap, prepare_quad_ambient_occlusion, prepare_quad_flat,
    LightSampler,
};
use mcrust::net::minecraft::client::renderer::lightmap_render_state_extractor::{
    decode_level, get_brightness, lightmap_color, LightmapRenderStateExtractor,
};
use mcrust::net::minecraft::client::renderer::sky_renderer::{
    moon_phase_index, sky_quads, star_quads, sunrise_quads, MOON_TEXTURES,
};
use mcrust::net::minecraft::client::renderer::state::lightmap_render_state::LightmapRenderState;
use mcrust::net::minecraft::core::direction::Direction;
use mcrust::net::minecraft::util::light_coords_util;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::extract_client_data;
use mcrust::platform::day_cycle::{DayCycle, DayState};
use std::collections::HashSet;
use std::path::PathBuf;

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

struct Sampler {
    solid: HashSet<[i32; 3]>,
    sky: i32,
    block: i32,
}
impl LightSampler for Sampler {
    fn light_coords(&self, _pos: [i32; 3]) -> i32 {
        light_coords_util::pack(self.block, self.sky)
    }
    fn shade_brightness(&self, pos: [i32; 3]) -> f32 {
        if self.solid.contains(&pos) {
            0.2
        } else {
            1.0
        }
    }
    fn light_permeable(&self, pos: [i32; 3]) -> bool {
        !self.solid.contains(&pos)
    }
    fn solid_render(&self, pos: [i32; 3]) -> bool {
        self.solid.contains(&pos)
    }
}

#[test]
fn light_coords_pack_and_smooth_blend() {
    assert_eq!(light_coords_util::FULL_BRIGHT, 15_728_880);
    assert_eq!(
        light_coords_util::pack(15, 15),
        light_coords_util::FULL_BRIGHT
    );
    assert_eq!(light_coords_util::block(light_coords_util::pack(3, 9)), 3);
    assert_eq!(light_coords_util::sky(light_coords_util::pack(3, 9)), 9);
    // Centre bright: dark neighbour becomes centre.
    let center = light_coords_util::pack(0, 15);
    let blended = light_coords_util::smooth_blend(0, center, center, center);
    assert_eq!(light_coords_util::smooth_sky(blended), 240);
    // Neighbour with block light but no sky inherits sky bits.
    let n = light_coords_util::pack(15, 0);
    let blended = light_coords_util::smooth_blend(n, center, center, center);
    assert_eq!(light_coords_util::smooth_block(blended), 60);
    assert_eq!(light_coords_util::smooth_sky(blended), 240);
    // Dim centre: no fix-up, plain average masked.
    let dim = light_coords_util::pack(0, 2);
    let blended = light_coords_util::smooth_blend(0, dim, dim, dim);
    assert_eq!(light_coords_util::smooth_sky(blended), 24);
    assert_eq!(
        light_coords_util::get_light_coords(light_coords_util::pack(0, 0), true, 0),
        light_coords_util::FULL_BRIGHT
    );
    assert_eq!(
        light_coords_util::block(light_coords_util::get_light_coords(
            light_coords_util::pack(0, 0),
            false,
            7
        )),
        7
    );
}

#[test]
fn ao_open_air_and_corner_occlusion() {
    assert_eq!(
        adjacency_corners(Direction::Up),
        [
            Direction::East,
            Direction::West,
            Direction::North,
            Direction::South
        ]
    );
    assert_eq!(ambient_vertex_remap(Direction::Up), [2, 3, 0, 1]);
    let open = Sampler {
        solid: HashSet::new(),
        sky: 15,
        block: 0,
    };
    let q = prepare_quad_ambient_occlusion(&open, [0, 0, 0], Direction::Up, true, Direction::Up);
    assert_eq!(q.brightness, [1.0; 4]);
    assert!(q
        .light_coords
        .iter()
        .all(|c| light_coords_util::smooth_sky(*c) == 240));
    // Solid east of the base darkens east vertices: level
    // (0.2+1+1+1)/4 = 0.8 on the two east corners.
    let mut solid = HashSet::new();
    solid.insert([1, 1, 0]);
    let sampler = Sampler {
        solid,
        sky: 15,
        block: 0,
    };
    let q = prepare_quad_ambient_occlusion(&sampler, [0, 0, 0], Direction::Up, true, Direction::Up);
    assert_eq!(q.brightness.iter().filter(|b| approx(**b, 0.8)).count(), 2);
    assert_eq!(q.brightness.iter().filter(|b| approx(**b, 1.0)).count(), 2);
    // Flat path: directional only.
    let q = prepare_quad_flat(
        &sampler,
        [0, 0, 0],
        Direction::North,
        true,
        Direction::North,
    );
    assert_eq!(q.brightness, [0.8; 4]);
}

#[test]
fn lightmap_curve_gamma_and_extractor() {
    assert_eq!(get_brightness(0.0), 0.0);
    assert_eq!(get_brightness(1.0), 1.0);
    assert!(approx(decode_level(240.0 / 255.0), 1.0));
    assert_eq!(decode_level(0.0), 0.0);
    let mut state = LightmapRenderState {
        block_factor: 1.4,
        sky_factor: 1.0,
        ..Default::default()
    };
    state.ambient_color = [10.0 / 255.0; 3];
    // Full sky, no block, gamma 0: ambient + sky = ~1.
    let c = lightmap_color(&state, [0.0, 240.0 / 255.0]);
    assert!(c.iter().all(|v| *v > 0.99), "{c:?}");
    // Darkness: ambient only.
    let c = lightmap_color(&state, [0.0, 0.0]);
    assert!(c.iter().all(|v| approx(*v, 10.0 / 255.0)), "{c:?}");
    // Gamma brightens mid light.
    state.brightness = 1.0;
    let bright = lightmap_color(&state, [0.0, 8.0 * 16.0 / 255.0]);
    state.brightness = 0.0;
    let plain = lightmap_color(&state, [0.0, 8.0 * 16.0 / 255.0]);
    assert!(bright[0] > plain[0]);
    // Extractor fills from day state.
    let day = day_state();
    let mut extractor = LightmapRenderStateExtractor::new();
    extractor.tick();
    let mut out = LightmapRenderState::default();
    extractor.extract(&mut out, &day, 0.5);
    assert!(approx(out.block_factor, 1.4) || (out.block_factor - 1.4).abs() < 0.1);
    assert_eq!(out.brightness, 0.5);
    assert_eq!(out.sky_factor, 1.0);
}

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

#[test]
fn day_cycle_timeline_day_night() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let jar = root.join("research/original/client.jar");
    let dest = std::env::temp_dir().join("mcrust-g7-test-data");
    let bytes = std::fs::read(&jar).expect("research JAR present");
    extract_client_data(&bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    let text = std::fs::read_to_string(dest.join("data/minecraft/timeline/day.json")).unwrap();
    let cycle = DayCycle::from_json(&text).unwrap();
    assert_eq!(cycle.period_ticks, 24000);
    let noon = cycle.state_at(6000);
    assert_eq!(noon.sky_darken, 0);
    assert_eq!(noon.sky_color_multiplier, [1.0; 3]);
    assert_eq!(noon.star_brightness, 0.0);
    let night = cycle.state_at(18000);
    assert_eq!(night.sky_darken, 11);
    assert_eq!(night.sky_color_multiplier, [0.0; 3]);
    assert!(night.star_brightness > 0.4);
    assert!(approx(night.sky_light_factor, 0.24));
    // Wrap: same state next day.
    assert_eq!(cycle.state_at(6000 + 24000).tick, 6000);
}

#[test]
fn sky_sun_moon_stars_sunrise() {
    assert_eq!(moon_phase_index(0), 0);
    assert_eq!(moon_phase_index(24000), 1);
    assert_eq!(moon_phase_index(24000 * 8), 0);
    assert!(MOON_TEXTURES[0].ends_with("full_moon"));
    let day = day_state();
    let quads = sky_quads([0.0, 64.0, 0.0], &day, 6000);
    assert_eq!(quads.len(), 2); // sun + moon, no stars/sunrise
    assert!(star_quads([0.0; 3], &day).is_empty());
    let mut night = day_state();
    night.star_brightness = 0.5;
    assert_eq!(star_quads([0.0; 3], &night).len(), 400);
    let mut sunrise = day_state();
    sunrise.sunrise_color = [0.5, 1.0, 0.6, 0.2];
    assert_eq!(sunrise_quads([0.0; 3], &sunrise).len(), 16);
    sunrise.sunrise_color[0] = 0.0;
    assert!(sunrise_quads([0.0; 3], &sunrise).is_empty());
}
