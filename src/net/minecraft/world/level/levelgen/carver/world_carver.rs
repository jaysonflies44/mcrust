//! Port of `net/minecraft/world/level/levelgen/carver/WorldCarver`
//! and CarvingMask/CarverOutput — G8, TESTED_PARTIAL. Decompiled
//! individually 2026-12-31. Blender filter deferred (stated).

use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::levelgen::vertical_anchor__context::Context;
use crate::platform::json::Value;

use super::canyon_world_carver::CanyonWorldCarver;
use super::cave_world_carver::CaveWorldCarver;

/// CarvingMask: bitset over the chunk column volume between
/// min_y and max_y (inclusive bounds as OG).
pub struct CarvingMask {
    min_y: i32,
    max_y: i32,
    mask: Vec<bool>,
    carved_count: usize,
}

impl CarvingMask {
    pub fn new(min_y: i32, max_y: i32) -> CarvingMask {
        let height = (max_y - min_y + 1).max(0) as usize;
        CarvingMask {
            min_y,
            max_y,
            mask: vec![false; 16 * 16 * height],
            carved_count: 0,
        }
    }

    pub fn min_y(&self) -> i32 {
        self.min_y
    }

    pub fn max_y(&self) -> i32 {
        self.max_y
    }

    pub fn is_empty(&self) -> bool {
        self.carved_count == 0
    }

    pub fn carved_count(&self) -> usize {
        self.carved_count
    }

    fn index(&self, x: i32, y: i32, z: i32) -> Option<usize> {
        if !(0..16).contains(&x) || !(0..16).contains(&z) || y < self.min_y || y > self.max_y {
            return None;
        }
        let height = (self.max_y - self.min_y + 1) as usize;
        Some((x as usize * 16 + z as usize) * height + (y - self.min_y) as usize)
    }

    /// CarverOutput.carve(x, y, z) with chunk-relative x/z.
    pub fn carve(&mut self, x: i32, y: i32, z: i32) {
        if let Some(index) = self.index(x, y, z) {
            if !self.mask[index] {
                self.mask[index] = true;
                self.carved_count += 1;
            }
        }
    }

    pub fn is_carved(&self, x: i32, y: i32, z: i32) -> bool {
        self.index(x, y, z).map(|i| self.mask[i]).unwrap_or(false)
    }
}

pub fn can_reach(
    chunk_pos: ChunkPos,
    x: f64,
    z: f64,
    current_step: i32,
    total_steps: i32,
    thickness: f32,
) -> bool {
    let x_mid = chunk_pos.get_middle_block_x() as f64;
    let z_mid = chunk_pos.get_middle_block_z() as f64;
    let xd = x - x_mid;
    let zd = z - z_mid;
    let remaining = (total_steps - current_step) as f64;
    let rr = thickness as f64 + 2.0 + 16.0;
    xd * xd + zd * zd - remaining * remaining <= rr * rr
}

/// WorldCarver.carveEllipsoid.
#[allow(clippy::too_many_arguments)] // OG signature
pub fn carve_ellipsoid(
    chunk_pos: ChunkPos,
    x: f64,
    y: f64,
    z: f64,
    horizontal_radius: f64,
    vertical_radius: f64,
    output: &mut CarvingMask,
    skip_checker: &dyn Fn(f64, f64, f64, i32) -> bool,
) {
    let center_x = chunk_pos.get_middle_block_x() as f64;
    let center_z = chunk_pos.get_middle_block_z() as f64;
    let max_delta = 16.0 + horizontal_radius * 2.0;
    if (x - center_x).abs() > max_delta || (z - center_z).abs() > max_delta {
        return;
    }
    let chunk_min_x = chunk_pos.get_min_block_x();
    let chunk_min_z = chunk_pos.get_min_block_z();
    let min_x_index = (mth::floor_f64(x - horizontal_radius) - chunk_min_x - 1).max(0);
    let max_x_index = (mth::floor_f64(x + horizontal_radius) - chunk_min_x).min(15);
    let min_y = (mth::floor_f64(y - vertical_radius) - 1).max(output.min_y());
    let max_y = (mth::floor_f64(y + vertical_radius) + 1).min(output.max_y());
    let min_z_index = (mth::floor_f64(z - horizontal_radius) - chunk_min_z - 1).max(0);
    let max_z_index = (mth::floor_f64(z + horizontal_radius) - chunk_min_z).min(15);
    for x_index in min_x_index..=max_x_index {
        let world_x = chunk_pos.get_block_x(x_index);
        let xd = (world_x as f64 + 0.5 - x) / horizontal_radius;
        for z_index in min_z_index..=max_z_index {
            let world_z = chunk_pos.get_block_z(z_index);
            let zd = (world_z as f64 + 0.5 - z) / horizontal_radius;
            if xd * xd + zd * zd >= 1.0 {
                continue;
            }
            for world_y in (min_y + 1..=max_y).rev() {
                let yd = (world_y as f64 - 0.5 - y) / vertical_radius;
                if !skip_checker(xd, yd, zd, world_y) {
                    output.carve(x_index, world_y, z_index);
                }
            }
        }
    }
}

/// One configured carver from JAR JSON.
#[derive(Debug, Clone)]
pub enum WorldCarver {
    Cave(CaveWorldCarver),
    Canyon(CanyonWorldCarver),
}

impl WorldCarver {
    pub fn from_json(value: &Value) -> Result<WorldCarver, String> {
        let kind = value
            .get("type")
            .and_then(Value::as_str)
            .ok_or("carver missing type")?;
        match kind {
            "minecraft:cave" => Ok(WorldCarver::Cave(CaveWorldCarver::from_json(value)?)),
            "minecraft:canyon" => Ok(WorldCarver::Canyon(CanyonWorldCarver::from_json(value)?)),
            other => Err(format!("unknown carver type {other}")),
        }
    }

    pub fn is_start_chunk(&self, random: &mut dyn RandomSource) -> bool {
        match self {
            WorldCarver::Cave(carver) => random.next_float() <= carver.probability,
            WorldCarver::Canyon(carver) => random.next_float() <= carver.probability,
        }
    }

    pub fn carve(
        &self,
        context: Context,
        random: &mut dyn RandomSource,
        chunk_pos: ChunkPos,
        source_chunk_pos: ChunkPos,
        output: &mut CarvingMask,
    ) -> bool {
        match self {
            WorldCarver::Cave(carver) => {
                carver.carve(context, random, chunk_pos, source_chunk_pos, output)
            }
            WorldCarver::Canyon(carver) => {
                carver.carve(context, random, chunk_pos, source_chunk_pos, output)
            }
        }
    }
}
