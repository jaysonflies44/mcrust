//! Port of `net/minecraft/world/level/levelgen/NoiseSpawnFinder` —
//! C3b, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! + bytecode-checked 2026-12-30.
//!
//! Exact radial search: initial candidate (0,0), then radius
//! 512..2048 step 512 around the best, then 32..512 step 32 around
//! the best. Angle/radius are float; candidate offsets are
//! `(int)(Math.sin(angle) * radius)` with double promotion.

use std::rc::Rc;

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::quart_pos::QuartPos;
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler_set::DensitySamplerSet;
use crate::net::minecraft::world::level::levelgen::noise_spawn_finder__result::Result;
use crate::net::minecraft::world::level::levelgen::spawn_target_point::SpawnTargetPoint;

const MAX_RADIUS: i64 = 2048;

pub struct NoiseSpawnFinder {
    result: Result,
}

impl NoiseSpawnFinder {
    fn new(
        target_points: &[SpawnTargetPoint],
        samplers: &dyn DensitySamplerSet,
        resolve: &dyn Fn(&Identifier) -> Rc<dyn DensityFunction>,
    ) -> NoiseSpawnFinder {
        let mut finder = NoiseSpawnFinder {
            result: get_spawn_position_and_fitness(samplers, target_points, resolve, 0, 0),
        };
        finder.radial_search(samplers, target_points, resolve, 2048.0, 512.0);
        finder.radial_search(samplers, target_points, resolve, 512.0, 32.0);
        finder
    }

    pub fn find_spawn_position(
        target_points: &[SpawnTargetPoint],
        samplers: &dyn DensitySamplerSet,
        resolve: &dyn Fn(&Identifier) -> Rc<dyn DensityFunction>,
    ) -> BlockPos {
        NoiseSpawnFinder::new(target_points, samplers, resolve)
            .result
            .location
    }

    fn radial_search(
        &mut self,
        samplers: &dyn DensitySamplerSet,
        target_points: &[SpawnTargetPoint],
        resolve: &dyn Fn(&Identifier) -> Rc<dyn DensityFunction>,
        max_radius: f32,
        radius_increment: f32,
    ) {
        let mut angle = 0.0f32;
        let mut radius = radius_increment;
        let search_origin = self.result.location;
        while radius <= max_radius {
            let x = search_origin.get_x() + ((angle as f64).sin() * radius as f64) as i32;
            let z = search_origin.get_z() + ((angle as f64).cos() * radius as f64) as i32;
            let candidate = get_spawn_position_and_fitness(samplers, target_points, resolve, x, z);
            if candidate.fitness < self.result.fitness {
                self.result = candidate;
            }
            angle += radius_increment / radius;
            if angle as f64 > std::f64::consts::PI * 2.0 {
                angle = 0.0;
                radius += radius_increment;
            }
        }
    }
}

fn get_spawn_position_and_fitness(
    samplers: &dyn DensitySamplerSet,
    target_points: &[SpawnTargetPoint],
    resolve: &dyn Fn(&Identifier) -> Rc<dyn DensityFunction>,
    block_x: i32,
    block_z: i32,
) -> Result {
    let quart_block_x = QuartPos::to_block(QuartPos::from_block(block_x));
    let quart_block_z = QuartPos::to_block(QuartPos::from_block(block_z));
    let mut min_fitness = i64::MAX;
    for point in target_points {
        min_fitness = min_fitness.min(point.sample_fitness(
            samplers,
            resolve,
            quart_block_x,
            0,
            quart_block_z,
        ));
    }
    let distance_bias_to_world_origin =
        mth::square_i64(block_x as i64) + mth::square_i64(block_z as i64);
    let fitness_with_distance =
        min_fitness * mth::square_i64(MAX_RADIUS) + distance_bias_to_world_origin;
    Result::new(BlockPos::new(block_x, 0, block_z), fitness_with_distance)
}
