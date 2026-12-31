//! Port of `net/minecraft/world/level/biome/CachedChunkBiomeResolver`
//! — G8, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! Quart noise biomes cached with a 1-quart margin (6 x ySize x
//! 6), fiddle values precomputed per quart cell, section fill
//! via uniform-cell shortcut or per-block zoom query — all
//! transcribed. Biome values are registry ids.

use std::collections::HashSet;

use super::biome_manager::{get_fiddle, next_fiddle_seed, prepare_fiddle_seed, NoiseBiomeResolver};
use crate::net::minecraft::core::quart_pos::QuartPos;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::chunk::paletted_container::PalettedContainer;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;

pub struct CachedChunkBiomeResolver {
    noise_biomes: Vec<i32>,
    fiddle: Vec<f64>,
    y_size: i32,
    min_quart_x: i32,
    min_quart_y: i32,
    min_quart_z: i32,
}

impl CachedChunkBiomeResolver {
    pub fn new(
        chunk_pos: ChunkPos,
        min_section_y: i32,
        sections_count: i32,
        noise_biome_resolver: &dyn NoiseBiomeResolver,
        biome_zoom_seed: i64,
    ) -> CachedChunkBiomeResolver {
        let min_quart_x = QuartPos::from_section(chunk_pos.x()) - 1;
        let min_quart_y = QuartPos::from_section(min_section_y) - 1;
        let min_quart_z = QuartPos::from_section(chunk_pos.z()) - 1;
        let y_size = sections_count * 4 + 2;
        let mut resolver = CachedChunkBiomeResolver {
            noise_biomes: vec![0; (6 * y_size * 6) as usize],
            fiddle: vec![0.0; (6 * y_size * 6 * 3) as usize],
            y_size,
            min_quart_x,
            min_quart_y,
            min_quart_z,
        };
        resolver.fill(noise_biome_resolver, biome_zoom_seed);
        resolver
    }

    fn fill(&mut self, noise_biome_resolver: &dyn NoiseBiomeResolver, seed: i64) {
        for x in 0..6 {
            for z in 0..6 {
                for y in 0..self.y_size {
                    let index = self.get_index(x, y, z);
                    let quart_x = self.min_quart_x + x;
                    let quart_y = self.min_quart_y + y;
                    let quart_z = self.min_quart_z + z;
                    self.noise_biomes[index] =
                        noise_biome_resolver.get_noise_biome(quart_x, quart_y, quart_z);
                    let fiddle_index = 3 * index;
                    let mut fiddle_seed = prepare_fiddle_seed(seed, quart_x, quart_y, quart_z);
                    self.fiddle[fiddle_index] = get_fiddle(fiddle_seed);
                    fiddle_seed = next_fiddle_seed(seed, fiddle_seed);
                    self.fiddle[fiddle_index + 1] = get_fiddle(fiddle_seed);
                    fiddle_seed = next_fiddle_seed(seed, fiddle_seed);
                    self.fiddle[fiddle_index + 2] = get_fiddle(fiddle_seed);
                }
            }
        }
    }

    fn get_index(&self, quart_x: i32, quart_y: i32, quart_z: i32) -> usize {
        ((quart_x * 6 + quart_z) * self.y_size + quart_y) as usize
    }

    fn get_noise_biome(&self, quart_x: i32, quart_y: i32, quart_z: i32) -> i32 {
        self.noise_biomes[self.get_index(quart_x, quart_y, quart_z)]
    }

    /// BiomeResolver.fillSection.
    pub fn fill_section(
        &self,
        biomes: &PalettedContainer<i32>,
        min_x: i32,
        min_y: i32,
        min_z: i32,
    ) -> PalettedContainer<i32> {
        let min_quart_y_in_section = QuartPos::from_block(min_y) - self.min_quart_y;
        let biome_count = self.count_possible_biomes_in_section(min_quart_y_in_section);
        let noise_biome = self.get_noise_biome(1, min_quart_y_in_section, 1);
        let mut new_biomes = biomes.recreate_with(noise_biome, mth::ceillog2(biome_count));
        if biome_count > 1 {
            self.fill_upscaled_biomes(&mut new_biomes, min_x, min_y, min_z);
        }
        new_biomes
    }

    fn count_possible_biomes_in_section(&self, min_quart_y_in_section: i32) -> i32 {
        let mut biome_set: HashSet<i32> = HashSet::new();
        for x in 0..6 {
            for z in 0..6 {
                for y in 0..6 {
                    biome_set.insert(self.get_noise_biome(x, min_quart_y_in_section + y - 1, z));
                }
            }
        }
        biome_set.len() as i32
    }

    fn fill_upscaled_biomes(
        &self,
        new_biomes: &mut PalettedContainer<i32>,
        min_x: i32,
        min_y: i32,
        min_z: i32,
    ) {
        let min_quart_y_below_section = QuartPos::from_block(min_y) - self.min_quart_y - 1;
        for quart_x in 0..5 {
            let from_x = get_interpolation_cell_start(quart_x);
            let to_x = get_interpolation_cell_end(quart_x);
            for quart_z in 0..5 {
                let from_z = get_interpolation_cell_start(quart_z);
                let to_z = get_interpolation_cell_end(quart_z);
                for quart_y in 0..5 {
                    let from_y = get_interpolation_cell_start(quart_y);
                    let to_y = get_interpolation_cell_end(quart_y);
                    if self.is_uniform_cell(quart_x, min_quart_y_below_section + quart_y, quart_z) {
                        new_biomes.fill_unchecked(
                            from_x,
                            from_y,
                            from_z,
                            to_x,
                            to_y,
                            to_z,
                            self.get_noise_biome(
                                quart_x,
                                min_quart_y_below_section + quart_y,
                                quart_z,
                            ),
                        );
                    } else {
                        self.fill_with_query(
                            new_biomes, min_x, min_y, min_z, from_x, from_y, from_z, to_x, to_z,
                            to_y,
                        );
                    }
                }
            }
        }
    }

    fn is_uniform_cell(&self, quart_x: i32, quart_y: i32, quart_z: i32) -> bool {
        let first = self.get_noise_biome(quart_x, quart_y, quart_z);
        first == self.get_noise_biome(quart_x, quart_y, quart_z + 1)
            && first == self.get_noise_biome(quart_x, quart_y + 1, quart_z)
            && first == self.get_noise_biome(quart_x, quart_y + 1, quart_z + 1)
            && first == self.get_noise_biome(quart_x + 1, quart_y, quart_z)
            && first == self.get_noise_biome(quart_x + 1, quart_y, quart_z + 1)
            && first == self.get_noise_biome(quart_x + 1, quart_y + 1, quart_z)
            && first == self.get_noise_biome(quart_x + 1, quart_y + 1, quart_z + 1)
    }

    #[allow(clippy::too_many_arguments)] // OG fillWithQuery shape
    fn fill_with_query(
        &self,
        new_biomes: &mut PalettedContainer<i32>,
        offset_x: i32,
        offset_y: i32,
        offset_z: i32,
        from_x: i32,
        from_y: i32,
        from_z: i32,
        to_x: i32,
        to_z: i32,
        to_y: i32,
    ) {
        for x in from_x..=to_x {
            for z in from_z..=to_z {
                for y in from_y..=to_y {
                    new_biomes.set_unchecked(
                        x,
                        y,
                        z,
                        self.get_biome(offset_x + x, offset_y + y, offset_z + z),
                    );
                }
            }
        }
    }

    /// BiomeResolver.getBiome (zoom query).
    pub fn get_biome(&self, x: i32, y: i32, z: i32) -> i32 {
        let abs_x = x - 2;
        let abs_y = y - 2;
        let abs_z = z - 2;
        let parent_x = (abs_x >> 2) - self.min_quart_x;
        let parent_y = (abs_y >> 2) - self.min_quart_y;
        let parent_z = (abs_z >> 2) - self.min_quart_z;
        let fract_x = (abs_x & 3) as f64 / 4.0;
        let fract_y = (abs_y & 3) as f64 / 4.0;
        let fract_z = (abs_z & 3) as f64 / 4.0;
        let mut min_i = 0;
        let mut min_fiddled_distance = f64::INFINITY;
        for i in 0..8 {
            let x_even = (i & 4) == 0;
            let y_even = (i & 2) == 0;
            let z_even = (i & 1) == 0;
            let corner_x = if x_even { parent_x } else { parent_x + 1 };
            let corner_y = if y_even { parent_y } else { parent_y + 1 };
            let corner_z = if z_even { parent_z } else { parent_z + 1 };
            let distance_x = if x_even { fract_x } else { fract_x - 1.0 };
            let distance_y = if y_even { fract_y } else { fract_y - 1.0 };
            let distance_z = if z_even { fract_z } else { fract_z - 1.0 };
            let next = self.get_fiddled_distance(
                self.get_index(corner_x, corner_y, corner_z),
                distance_x,
                distance_y,
                distance_z,
            );
            if min_fiddled_distance > next {
                min_i = i;
                min_fiddled_distance = next;
            }
        }
        let biome_x = if (min_i & 4) == 0 {
            parent_x
        } else {
            parent_x + 1
        };
        let biome_y = if (min_i & 2) == 0 {
            parent_y
        } else {
            parent_y + 1
        };
        let biome_z = if (min_i & 1) == 0 {
            parent_z
        } else {
            parent_z + 1
        };
        self.get_noise_biome(biome_x, biome_y, biome_z)
    }

    fn get_fiddled_distance(
        &self,
        index: usize,
        distance_x: f64,
        distance_y: f64,
        distance_z: f64,
    ) -> f64 {
        let fiddle_index = 3 * index;
        square(distance_x + self.fiddle[fiddle_index])
            + square(distance_y + self.fiddle[fiddle_index + 1])
            + square(distance_z + self.fiddle[fiddle_index + 2])
    }
}

fn get_interpolation_cell_end(quart: i32) -> i32 {
    (QuartPos::to_block(quart) + 2).min(16) - 1
}

fn get_interpolation_cell_start(quart: i32) -> i32 {
    (QuartPos::to_block(quart) - 2).max(0)
}

fn square(value: f64) -> f64 {
    value * value
}
