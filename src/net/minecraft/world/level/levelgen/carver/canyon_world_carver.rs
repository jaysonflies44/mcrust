//! Port of `net/minecraft/world/level/levelgen/carver/CanyonWorldCarver`
//! — G8, TESTED_PARTIAL. Decompiled individually 2026-12-31;
//! config from JAR carver JSON.

use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::{
    create_thread_local_instance_with_seed, RandomSource,
};
use crate::net::minecraft::util::valueproviders::float_provider::FloatProvider;
use crate::net::minecraft::util::valueproviders::int_provider::float_of;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::levelgen::heightproviders::height_provider::HeightProvider;
use crate::net::minecraft::world::level::levelgen::vertical_anchor__context::Context;
use crate::platform::json::Value;

use super::world_carver::{can_reach, carve_ellipsoid, CarvingMask};

#[derive(Debug, Clone)]
pub struct CanyonShape {
    pub distance_factor: FloatProvider,
    pub thickness: FloatProvider,
    pub width_smoothness: i32,
    pub horizontal_radius_factor: FloatProvider,
    pub vertical_radius_default_factor: f32,
    pub vertical_radius_center_factor: f32,
    pub y_scale: FloatProvider,
}

#[derive(Debug, Clone)]
pub struct CanyonWorldCarver {
    pub probability: f32,
    pub y: HeightProvider,
    pub vertical_rotation: FloatProvider,
    pub shape: CanyonShape,
}

impl CanyonWorldCarver {
    pub fn from_json(value: &Value) -> Result<CanyonWorldCarver, String> {
        let field = |parent: &Value, name: &str| {
            parent
                .get(name)
                .cloned()
                .ok_or_else(|| format!("canyon carver missing {name}"))
        };
        let shape = field(value, "shape")?;
        Ok(CanyonWorldCarver {
            probability: float_of(&field(value, "probability")?)?,
            y: HeightProvider::from_json(&field(value, "y")?)?,
            vertical_rotation: FloatProvider::from_json(&field(value, "vertical_rotation")?)?,
            shape: CanyonShape {
                distance_factor: FloatProvider::from_json(&field(&shape, "distance_factor")?)?,
                thickness: FloatProvider::from_json(&field(&shape, "thickness")?)?,
                width_smoothness: field(&shape, "width_smoothness")?
                    .as_u64()
                    .ok_or("width_smoothness not a number")?
                    as i32,
                horizontal_radius_factor: FloatProvider::from_json(&field(
                    &shape,
                    "horizontal_radius_factor",
                )?)?,
                vertical_radius_default_factor: float_of(&field(
                    &shape,
                    "vertical_radius_default_factor",
                )?)?,
                vertical_radius_center_factor: float_of(&field(
                    &shape,
                    "vertical_radius_center_factor",
                )?)?,
                y_scale: FloatProvider::from_json(&field(&shape, "y_scale")?)?,
            },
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
        let x = source_chunk_pos.get_block_x(random.next_int_bound(16)) as f64;
        let y = self.y.sample(random, context) as f64;
        let z = source_chunk_pos.get_block_z(random.next_int_bound(16)) as f64;
        let horizontal_rotation = random.next_float() * (std::f32::consts::PI * 2.0);
        let vertical_rotation = self.vertical_rotation.sample(random);
        let y_scale = self.shape.y_scale.sample(random) as f64;
        let thickness = self.shape.thickness.sample(random);
        let distance = (max_distance as f32 * self.shape.distance_factor.sample(random)) as i32;
        let tunnel_seed = random.next_long();
        self.do_carve(
            context,
            chunk_pos,
            tunnel_seed,
            x,
            y,
            z,
            thickness,
            horizontal_rotation,
            vertical_rotation,
            0,
            distance,
            y_scale,
            output,
        );
        true
    }

    #[allow(clippy::too_many_arguments)] // OG doCarve shape
    fn do_carve(
        &self,
        context: Context,
        chunk_pos: ChunkPos,
        tunnel_seed: i64,
        mut x: f64,
        mut y: f64,
        mut z: f64,
        thickness: f32,
        mut horizontal_rotation: f32,
        mut vertical_rotation: f32,
        step: i32,
        distance: i32,
        y_scale: f64,
        output: &mut CarvingMask,
    ) {
        let mut random = create_thread_local_instance_with_seed(tunnel_seed);
        let width_factor_per_height = self.init_width_factors(context, random.as_mut());
        let mut y_rota = 0.0f32;
        let mut x_rota = 0.0f32;
        for current_step in step..distance {
            let mut horizontal_radius = 1.5
                + mth::sin(current_step as f64 * std::f64::consts::PI / distance as f64) as f64
                    * thickness as f64;
            let mut vertical_radius = horizontal_radius * y_scale;
            horizontal_radius *= self.shape.horizontal_radius_factor.sample(random.as_mut()) as f64;
            vertical_radius = self.update_vertical_radius(
                random.as_mut(),
                vertical_radius,
                distance,
                current_step,
            );
            let xc = mth::cos(vertical_rotation as f64);
            let xs = mth::sin(vertical_rotation as f64);
            x += (mth::cos(horizontal_rotation as f64) * xc) as f64;
            y += xs as f64;
            z += (mth::sin(horizontal_rotation as f64) * xc) as f64;
            vertical_rotation *= 0.7;
            vertical_rotation += x_rota * 0.05;
            horizontal_rotation += y_rota * 0.05;
            x_rota *= 0.8;
            y_rota *= 0.5;
            x_rota += (random.next_float() - random.next_float()) * random.next_float() * 2.0;
            y_rota += (random.next_float() - random.next_float()) * random.next_float() * 4.0;
            if random.next_int_bound(4) != 0 {
                if !can_reach(chunk_pos, x, z, current_step, distance, thickness) {
                    return;
                }
                let min_y = context.min_y;
                let width_factors = &width_factor_per_height;
                let skip_checker = |xd: f64, yd: f64, zd: f64, world_y: i32| {
                    let y_index = (world_y - min_y) as usize;
                    (xd * xd + zd * zd) * width_factors[y_index - 1] as f64 + yd * yd / 6.0 >= 1.0
                };
                carve_ellipsoid(
                    chunk_pos,
                    x,
                    y,
                    z,
                    horizontal_radius,
                    vertical_radius,
                    output,
                    &skip_checker,
                );
            }
        }
    }

    fn init_width_factors(&self, context: Context, random: &mut dyn RandomSource) -> Vec<f32> {
        let depth = context.height;
        let mut width_factor_per_height = vec![0.0f32; depth as usize];
        let mut width_factor = 1.0f32;
        for y_index in 0..depth {
            if y_index == 0 || random.next_int_bound(self.shape.width_smoothness) == 0 {
                width_factor = 1.0 + random.next_float() * random.next_float();
            }
            width_factor_per_height[y_index as usize] = width_factor * width_factor;
        }
        width_factor_per_height
    }

    fn update_vertical_radius(
        &self,
        random: &mut dyn RandomSource,
        vertical_radius: f64,
        distance: i32,
        current_step: i32,
    ) -> f64 {
        let vertical_multiplier = 1.0 - (0.5 - current_step as f32 / distance as f32).abs() * 2.0;
        let factor = self.shape.vertical_radius_default_factor
            + self.shape.vertical_radius_center_factor * vertical_multiplier;
        factor as f64 * vertical_radius * mth::random_between(random, 0.75, 1.0) as f64
    }
}
