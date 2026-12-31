//! Port of `net/minecraft/world/level/levelgen/carver/CaveWorldCarver`
//! — G8, TESTED_PARTIAL. Decompiled individually 2026-12-31;
//! config from JAR carver JSON (cave, cave_extra_underground,
//! nether_cave parsed but out of overworld scope).

use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::{
    create_thread_local_instance_with_seed, RandomSource,
};
use crate::net::minecraft::util::valueproviders::float_provider::FloatProvider;
use crate::net::minecraft::util::valueproviders::int_provider::{float_of, IntProvider};
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::levelgen::heightproviders::height_provider::HeightProvider;
use crate::net::minecraft::world::level::levelgen::vertical_anchor__context::Context;
use crate::platform::json::Value;

use super::world_carver::{can_reach, carve_ellipsoid, CarvingMask};

#[derive(Debug, Clone)]
pub struct CaveWorldCarver {
    pub probability: f32,
    pub y: HeightProvider,
    pub count: IntProvider,
    pub thickness: FloatProvider,
    pub weird_thickness_bias: bool,
    pub room_vertical_radius_multiplier: FloatProvider,
    pub horizontal_radius_multiplier: FloatProvider,
    pub vertical_radius_multiplier: FloatProvider,
    pub start_vertical_radius_multiplier: FloatProvider,
    pub floor_level: FloatProvider,
}

impl CaveWorldCarver {
    pub fn from_json(value: &Value) -> Result<CaveWorldCarver, String> {
        let field = |name: &str| {
            value
                .get(name)
                .ok_or_else(|| format!("cave carver missing {name}"))
        };
        Ok(CaveWorldCarver {
            probability: float_of(field("probability")?)?,
            y: HeightProvider::from_json(field("y")?)?,
            count: IntProvider::from_json(field("count")?)?,
            thickness: FloatProvider::from_json(field("thickness")?)?,
            weird_thickness_bias: value
                .get("weird_thickness_bias")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            room_vertical_radius_multiplier: FloatProvider::from_json(field(
                "room_vertical_radius_multiplier",
            )?)?,
            horizontal_radius_multiplier: FloatProvider::from_json(field(
                "horizontal_radius_multiplier",
            )?)?,
            vertical_radius_multiplier: FloatProvider::from_json(field(
                "vertical_radius_multiplier",
            )?)?,
            start_vertical_radius_multiplier: match value.get("start_vertical_radius_multiplier") {
                Some(v) => FloatProvider::from_json(v)?,
                None => FloatProvider::Constant(1.0),
            },
            floor_level: FloatProvider::from_json(field("floor_level")?)?,
        })
    }

    pub fn carve(
        &self,
        context: Context,
        random: &mut dyn RandomSource,
        chunk_pos: ChunkPos,
        source_chunk_pos: ChunkPos,
        output: &mut CarvingMask,
    ) -> bool {
        let max_distance = (4 * 2 - 1) * 16;
        let cave_count = self.count.sample(random);
        for _ in 0..cave_count {
            let x = source_chunk_pos.get_block_x(random.next_int_bound(16)) as f64;
            let y = self.y.sample(random, context) as f64;
            let z = source_chunk_pos.get_block_z(random.next_int_bound(16)) as f64;
            let horizontal_radius_multiplier =
                self.horizontal_radius_multiplier.sample(random) as f64;
            let vertical_radius_multiplier = self.vertical_radius_multiplier.sample(random) as f64;
            let start_vertical_radius_multiplier =
                self.start_vertical_radius_multiplier.sample(random) as f64;
            let floor_level = self.floor_level.sample(random) as f64;
            let skip_checker = |xd: f64, yd: f64, zd: f64, _world_y: i32| {
                yd <= floor_level || xd * xd + yd * yd + zd * zd >= 1.0
            };
            let mut tunnels = 1;
            if random.next_int_bound(4) == 0 {
                let y_scale = self.room_vertical_radius_multiplier.sample(random) as f64;
                let thickness = 1.0 + random.next_float() * 6.0;
                let horizontal_radius =
                    1.5 + mth::sin(std::f64::consts::PI / 2.0) as f64 * thickness as f64;
                let vertical_radius = horizontal_radius * y_scale;
                carve_ellipsoid(
                    chunk_pos,
                    x + 1.0,
                    y,
                    z,
                    horizontal_radius,
                    vertical_radius,
                    output,
                    &skip_checker,
                );
                tunnels += random.next_int_bound(4);
            }
            for _ in 0..tunnels {
                let horizontal_rotation = random.next_float() * (std::f32::consts::PI * 2.0);
                let vertical_rotation = (random.next_float() - 0.5) / 4.0;
                let thickness = self.get_thickness(random);
                let distance = max_distance - random.next_int_bound(max_distance / 4);
                let tunnel_seed = random.next_long();
                self.create_tunnel(
                    chunk_pos,
                    tunnel_seed,
                    x,
                    y,
                    z,
                    horizontal_radius_multiplier,
                    vertical_radius_multiplier,
                    thickness,
                    horizontal_rotation,
                    vertical_rotation,
                    0,
                    distance,
                    start_vertical_radius_multiplier,
                    output,
                    &skip_checker,
                );
            }
        }
        true
    }

    fn get_thickness(&self, random: &mut dyn RandomSource) -> f32 {
        let mut thickness = self.thickness.sample(random);
        if self.weird_thickness_bias && random.next_int_bound(10) == 0 {
            thickness *= random.next_float() * random.next_float() * 3.0 + 1.0;
        }
        thickness
    }

    #[allow(clippy::too_many_arguments)] // OG createTunnel shape
    fn create_tunnel(
        &self,
        chunk_pos: ChunkPos,
        tunnel_seed: i64,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        horizontal_radius_multiplier: f64,
        vertical_radius_multiplier: f64,
        thickness: f32,
        mut horizontal_rotation: f32,
        mut vertical_rotation: f32,
        step: i32,
        dist: i32,
        y_scale: f64,
        output: &mut CarvingMask,
        skip_checker: &dyn Fn(f64, f64, f64, i32) -> bool,
    ) {
        let mut random = create_thread_local_instance_with_seed(tunnel_seed);
        let split_point = random.next_int_bound(dist / 2) + dist / 4;
        let steep = random.next_int_bound(6) == 0;
        let mut y_rota = 0.0f32;
        let mut x_rota = 0.0f32;
        for current_step in step..dist {
            let horizontal_radius = 1.5
                + mth::sin(std::f64::consts::PI * current_step as f64 / dist as f64) as f64
                    * thickness as f64;
            let vertical_radius = horizontal_radius * y_scale;
            let cos_x = mth::cos(vertical_rotation as f64);
            x += (mth::cos(horizontal_rotation as f64) * cos_x) as f64;
            y += mth::sin(vertical_rotation as f64) as f64;
            z += (mth::sin(horizontal_rotation as f64) * cos_x) as f64;
            vertical_rotation *= if steep { 0.92 } else { 0.7 };
            vertical_rotation += x_rota * 0.1;
            horizontal_rotation += y_rota * 0.1;
            x_rota *= 0.9;
            y_rota *= 0.75;
            x_rota += (random.next_float() - random.next_float()) * random.next_float() * 2.0;
            y_rota += (random.next_float() - random.next_float()) * random.next_float() * 4.0;
            if current_step == split_point && thickness > 1.0 {
                let seed_a = random.next_long();
                let thickness_a = random.next_float() * 0.5 + 0.5;
                self.create_tunnel(
                    chunk_pos,
                    seed_a,
                    x,
                    y,
                    z,
                    horizontal_radius_multiplier,
                    vertical_radius_multiplier,
                    thickness_a,
                    horizontal_rotation - std::f32::consts::PI / 2.0,
                    vertical_rotation / 3.0,
                    current_step,
                    dist,
                    1.0,
                    output,
                    skip_checker,
                );
                let seed_b = random.next_long();
                let thickness_b = random.next_float() * 0.5 + 0.5;
                self.create_tunnel(
                    chunk_pos,
                    seed_b,
                    x,
                    y,
                    z,
                    horizontal_radius_multiplier,
                    vertical_radius_multiplier,
                    thickness_b,
                    horizontal_rotation + std::f32::consts::PI / 2.0,
                    vertical_rotation / 3.0,
                    current_step,
                    dist,
                    1.0,
                    output,
                    skip_checker,
                );
                return;
            }
            if random.next_int_bound(4) != 0 {
                if !can_reach(chunk_pos, x, z, current_step, dist, thickness) {
                    return;
                }
                carve_ellipsoid(
                    chunk_pos,
                    x,
                    y,
                    z,
                    horizontal_radius * horizontal_radius_multiplier,
                    vertical_radius * vertical_radius_multiplier,
                    output,
                    skip_checker,
                );
            }
        }
    }
}
