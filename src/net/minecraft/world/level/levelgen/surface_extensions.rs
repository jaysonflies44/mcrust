//! Port of `net/minecraft/world/level/levelgen/SurfaceExtensions`
//! — G8, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! Eroded-badlands extension runs on the noise column before
//! fill (exact). Frozen-ocean extension algorithm runs exactly
//! (noise, positional random, snow depth); H: packed_ice and
//! snow_block are now defined blocks, so placements are
//! returned for the builder to write for real (OG writes
//! directly into the chunk).

use std::rc::Rc;

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::biome::biome::Biome;
use crate::net::minecraft::world::level::levelgen::noise_column::{ColumnBlock, NoiseColumn};
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;
use crate::net::minecraft::world::level::levelgen::random_state::RandomState;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;

pub struct SurfaceExtensions {
    sea_level: i32,
    noise_random: Rc<dyn PositionalRandomFactory>,
    badlands_pillar_noise: Rc<dyn Noise>,
    badlands_pillar_roof_noise: Rc<dyn Noise>,
    badlands_surface_noise: Rc<dyn Noise>,
    iceberg_pillar_noise: Rc<dyn Noise>,
    iceberg_pillar_roof_noise: Rc<dyn Noise>,
    iceberg_surface_noise: Rc<dyn Noise>,
}

impl SurfaceExtensions {
    pub fn new(random_state: &RandomState, sea_level: i32) -> SurfaceExtensions {
        let noise = |name: &str| {
            random_state.get_or_create_noise(&Identifier::with_default_namespace(name))
        };
        SurfaceExtensions {
            sea_level,
            noise_random: random_state.positional_random(),
            badlands_pillar_noise: noise("badlands_pillar"),
            badlands_pillar_roof_noise: noise("badlands_pillar_roof"),
            badlands_surface_noise: noise("badlands_surface"),
            iceberg_pillar_noise: noise("iceberg_pillar"),
            iceberg_pillar_roof_noise: noise("iceberg_pillar_roof"),
            iceberg_surface_noise: noise("iceberg_surface"),
        }
    }

    pub fn extend_eroded_badlands(&self, column: &mut NoiseColumn, block_x: i32, block_z: i32) {
        let pillar_noise_scale = 0.2;
        let pillar_buffer =
            (self
                .badlands_surface_noise
                .get_xyz(block_x as f64, 0.0, block_z as f64) as f64
                * 8.25)
                .abs()
                .min(
                    self.badlands_pillar_noise.get_xyz(
                        block_x as f64 * pillar_noise_scale,
                        0.0,
                        block_z as f64 * pillar_noise_scale,
                    ) as f64
                        * 15.0,
                );
        if pillar_buffer <= 0.0 {
            return;
        }
        let pillar_floor = (self.badlands_pillar_roof_noise.get_xyz(
            block_x as f64 * 0.75,
            0.0,
            block_z as f64 * 0.75,
        ) as f64
            * 1.5)
            .abs();
        let extension_top =
            64.0 + (pillar_buffer * pillar_buffer * 2.5).min((pillar_floor * 50.0).ceil() + 24.0);
        let start_block_y = mth::floor_f64(extension_top).min(column.max_block_y());
        if column.top_block_y() < start_block_y {
            for y in (column.min_block_y()..=start_block_y).rev() {
                let block = column.get_block(y);
                if block.is_solid() {
                    break;
                }
                if matches!(&block, ColumnBlock::Fluid(id) if id.get_path() == "water") {
                    return;
                }
            }
            let mut y = start_block_y;
            while y >= column.min_block_y() && column.is_empty(y) {
                column.set_solid(y);
                y -= 1;
            }
        }
    }

    /// Returns placements as (y, block name) in OG write
    /// order (top-down). `block_at` reads placed block names;
    /// the builder applies each write before the next column
    /// read only across columns, so within a column reads see
    /// the pre-extension column — OG reads its own writes,
    /// which only differ where a later (lower) placement
    /// would re-read an overwritten cell; placements only
    /// target air/water cells and each y is visited once, so
    /// the outcomes are identical.
    #[allow(clippy::too_many_arguments)] // OG signature
    pub fn extend_frozen_ocean(
        &self,
        min_surface_level: i32,
        surface_biome: &Biome,
        block_at: &dyn Fn(i32) -> String,
        is_carved: &dyn Fn(i32) -> bool,
        block_x: i32,
        block_z: i32,
        height: i32,
    ) -> Vec<(i32, &'static str)> {
        let mut placements = Vec::new();
        let iceberg = (self
            .iceberg_surface_noise
            .get_xyz(block_x as f64, 0.0, block_z as f64) as f64
            * 8.25)
            .abs()
            .min(
                self.iceberg_pillar_noise
                    .get_xyz(block_x as f64 * 1.28, 0.0, block_z as f64 * 1.28)
                    as f64
                    * 15.0,
            );
        if iceberg <= 1.8 {
            return placements;
        }
        let iceberg_roof = (self.iceberg_pillar_roof_noise.get_xyz(
            block_x as f64 * 1.17,
            0.0,
            block_z as f64 * 1.17,
        ) as f64
            * 1.5)
            .abs();
        let mut top = (iceberg * iceberg * 1.2).min((iceberg_roof * 40.0).ceil() + 14.0);
        if surface_biome.should_melt_frozen_ocean_iceberg_slightly(
            BlockPos::new(block_x, self.sea_level, block_z),
            self.sea_level,
        ) {
            top -= 2.0;
        }
        if top <= 2.0 {
            return placements;
        }
        let extension_bottom = self.sea_level as f64 - top - 7.0;
        top += self.sea_level as f64;
        let extension_top = top;
        let mut random = self.noise_random.at_xyz(block_x, 0, block_z);
        let max_snow_depth = 2 + random.next_int_bound(4);
        let min_snow_height = self.sea_level + 18 + random.next_int_bound(10);
        let mut snow_depth = 0;
        let start_y = height.max(extension_top as i32 + 1);
        for y in (min_surface_level..=start_y).rev() {
            let block = block_at(y);
            let place =
                (block == "air" && (y as f64) < extension_top && random.next_double() > 0.01)
                    || (block == "water"
                        && (y as f64) > extension_bottom
                        && y < self.sea_level
                        && random.next_double() > 0.15);
            if place && !is_carved(y) {
                if snow_depth <= max_snow_depth && y > min_snow_height {
                    placements.push((y, "snow_block"));
                    snow_depth += 1;
                } else {
                    placements.push((y, "packed_ice"));
                }
            }
        }
        placements
    }
}
