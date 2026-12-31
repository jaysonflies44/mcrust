//! Port of `net/minecraft/world/level/biome/NoiseBiomeChunk` —
//! G8, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! Quart-resolution (4x4x4 per section) noise biome storage,
//! filled at the NOISE_BIOMES chunk status from the biome
//! source resolver. Section biome containers (16x16x16 zoomed)
//! are filled from this at the BIOMES status.

use super::biome_manager::NoiseBiomeResolver;
use crate::net::minecraft::core::quart_pos::QuartPos;
use crate::net::minecraft::world::level::chunk::paletted_container::PalettedContainer;
use crate::net::minecraft::world::level::chunk::paletted_container_factory::PalettedContainerFactory;
use crate::net::minecraft::world::level::chunk::paletted_container_ro::PalettedContainerRO;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::level_height_accessor::{
    LevelHeightAccessor, LevelHeightAccessorImpl,
};

#[derive(Clone)]
pub struct NoiseBiomeChunk {
    noise_biome_sections: Vec<PalettedContainer<i32>>,
    y_size: i32,
    min_quart_x: i32,
    min_quart_y: i32,
    min_quart_z: i32,
}

impl NoiseBiomeChunk {
    pub fn new(
        height_accessor: LevelHeightAccessorImpl,
        pos: ChunkPos,
        container_factory: &PalettedContainerFactory,
    ) -> NoiseBiomeChunk {
        NoiseBiomeChunk {
            noise_biome_sections: (0..height_accessor.get_sections_count())
                .map(|_| container_factory.create_for_noise_biomes())
                .collect(),
            y_size: height_accessor.get_sections_count() * 4,
            min_quart_x: QuartPos::from_section(pos.x()),
            min_quart_y: QuartPos::from_section(height_accessor.get_min_section_y()),
            min_quart_z: QuartPos::from_section(pos.z()),
        }
    }

    pub fn fill_sections(
        &mut self,
        container_factory: &PalettedContainerFactory,
        noise_biome_resolver: &dyn NoiseBiomeResolver,
        height_accessor: LevelHeightAccessorImpl,
    ) {
        let min_section_y =
            height_accessor.get_min_section_y() - QuartPos::to_section(self.min_quart_y);
        for i in min_section_y..height_accessor.get_sections_count() {
            let min_quart_y_in_section = self.min_quart_y + i * 4;
            let min_quart_x = self.min_quart_x;
            let min_quart_z = self.min_quart_z;
            self.noise_biome_sections[i as usize] = container_factory
                .create_for_noise_biomes_initializer(&|quart_x, quart_y, quart_z| {
                    noise_biome_resolver.get_noise_biome(
                        min_quart_x + quart_x,
                        min_quart_y_in_section + quart_y,
                        min_quart_z + quart_z,
                    )
                });
        }
    }

    pub fn sections(&self) -> &[PalettedContainer<i32>] {
        &self.noise_biome_sections
    }
}

impl NoiseBiomeResolver for NoiseBiomeChunk {
    fn get_noise_biome(&self, quart_x: i32, quart_y: i32, quart_z: i32) -> i32 {
        let clamped_quart_y = (quart_y - self.min_quart_y).clamp(0, self.y_size - 1);
        let section_index = QuartPos::to_section(clamped_quart_y);
        self.noise_biome_sections[section_index as usize].get(
            quart_x & 3,
            clamped_quart_y & 3,
            quart_z & 3,
        )
    }
}
