//! Port of `net/minecraft/world/level/chunk/ChunkAccess` — C2,
//! TESTED_PARTIAL (composition struct inside LevelChunk; OG abstract
//! class).
//!
//! Decompiled individually 2026-12-30. NO_FILLED_SECTION=-1;
//! sections sized getSectionsCount(), missing replaced from factory;
//! heightmaps EnumMap -> [Option<Heightmap>; 6] by Types id;
//! getHighestFilledSectionIndex top-down hasOnlyAir scan;
//! getHighestSectionPosition -1 -> minY else sectionToBlockCoord;
//! isYSpaceEmpty clamps and steps y+=16; unsaved/tryMarkSaved;
//! inhabitedTime; isLightCorrect/setLightCorrect(+markUnsaved);
//! getBiome clamps Y (Math.clamp) + sectionRelative coords.
//! G8: quart NoiseBiomeChunk storage (NOISE_BIOMES status),
//! fillBiomes from CachedChunkBiomeResolver (BIOMES status,
//! 16^3 zoomed section containers), collectBiomesInPalette.
//! Deferred: structures, block entities, postProcessing,
//! blending/upgrade data, ticks, listener registry.

use super::level_chunk_section::LevelChunkSection;
use super::paletted_container_factory::PalettedContainerFactory;
use super::paletted_container_ro::PalettedContainerRO;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::world::level::biome::biome_manager::NoiseBiomeResolver;
use crate::net::minecraft::world::level::biome::cached_chunk_biome_resolver::CachedChunkBiomeResolver;
use crate::net::minecraft::world::level::biome::noise_biome_chunk::NoiseBiomeChunk;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::level_height_accessor::{
    LevelHeightAccessor, LevelHeightAccessorImpl,
};
use crate::net::minecraft::world::level::levelgen::heightmap::{Heightmap, Types};
use crate::net::minecraft::world::level::lighting::chunk_sky_light_sources::ChunkSkyLightSources;

pub const NO_FILLED_SECTION: i32 = -1;

#[derive(Clone)]
pub struct ChunkAccess {
    chunk_pos: ChunkPos,
    level_height_accessor: LevelHeightAccessorImpl,
    sections: Vec<LevelChunkSection>,
    heightmaps: [Option<Heightmap>; 6],
    unsaved: bool,
    is_light_correct: bool,
    inhabited_time: i64,
    /// C4: ChunkAccess.skyLightSources (created in ctor from the
    /// height accessor; fillFrom called by lighting integration).
    sky_light_sources: ChunkSkyLightSources,
    /// G8: ProtoChunk.noiseBiomeChunk (quart storage); None
    /// until NOISE_BIOMES generation or for loaded chunks.
    noise_biome_chunk: Option<NoiseBiomeChunk>,
}

impl ChunkAccess {
    pub fn new(
        chunk_pos: ChunkPos,
        level_height_accessor: LevelHeightAccessorImpl,
        container_factory: &PalettedContainerFactory,
        inhabited_time: i64,
        sections: Option<Vec<Option<LevelChunkSection>>>,
    ) -> Self {
        let count = level_height_accessor.get_sections_count() as usize;
        let mut built: Vec<Option<LevelChunkSection>> = vec![None; count];
        if let Some(given) = sections {
            if given.len() == count {
                built = given;
            }
            // else OG warns and keeps all-missing; warning deferred.
        }
        let sections = built
            .into_iter()
            .map(|s| s.unwrap_or_else(|| LevelChunkSection::from_factory(container_factory)))
            .collect();
        Self {
            chunk_pos,
            level_height_accessor,
            sections,
            heightmaps: Default::default(),
            unsaved: false,
            is_light_correct: false,
            inhabited_time,
            sky_light_sources: ChunkSkyLightSources::new(level_height_accessor),
            noise_biome_chunk: None,
        }
    }

    pub fn get_highest_filled_section_index(&self) -> i32 {
        for index in (0..self.sections.len()).rev() {
            if !self.sections[index].has_only_air() {
                return index as i32;
            }
        }
        NO_FILLED_SECTION
    }

    pub fn get_highest_section_position(&self) -> i32 {
        let section_index = self.get_highest_filled_section_index();
        if section_index == NO_FILLED_SECTION {
            self.get_min_y()
        } else {
            SectionPos::section_to_block_coord(
                self.level_height_accessor
                    .get_section_y_from_section_index(section_index),
            )
        }
    }

    pub fn get_sections(&self) -> &[LevelChunkSection] {
        &self.sections
    }

    pub fn get_section(&self, section_index: i32) -> &LevelChunkSection {
        &self.sections[section_index as usize]
    }

    pub fn get_section_mut(&mut self, section_index: i32) -> &mut LevelChunkSection {
        &mut self.sections[section_index as usize]
    }

    pub fn get_pos(&self) -> ChunkPos {
        self.chunk_pos
    }

    pub fn is_y_space_empty(&self, y_start_inclusive: i32, y_end_inclusive: i32) -> bool {
        let mut y_start = y_start_inclusive;
        let mut y_end = y_end_inclusive;
        if y_start < self.get_min_y() {
            y_start = self.get_min_y();
        }
        if y_end > self.get_max_y() {
            y_end = self.get_max_y();
        }
        let mut y = y_start;
        while y <= y_end {
            let index = self.level_height_accessor.get_section_index(y);
            if !self.get_section(index).has_only_air() {
                return false;
            }
            y += 16;
        }
        true
    }

    pub fn mark_unsaved(&mut self) {
        self.unsaved = true;
    }

    pub fn try_mark_saved(&mut self) -> bool {
        if self.unsaved {
            self.unsaved = false;
            true
        } else {
            false
        }
    }

    pub fn is_unsaved(&self) -> bool {
        self.unsaved
    }

    pub fn get_inhabited_time(&self) -> i64 {
        self.inhabited_time
    }

    pub fn increment_inhabited_time(&mut self) {
        self.inhabited_time += 1;
    }

    pub fn set_inhabited_time(&mut self, inhabited_time: i64) {
        self.inhabited_time = inhabited_time;
    }

    pub fn is_light_correct(&self) -> bool {
        self.is_light_correct
    }

    pub fn set_light_correct(&mut self, is_light_correct: bool) {
        self.is_light_correct = is_light_correct;
        self.mark_unsaved();
    }

    pub fn get_min_y(&self) -> i32 {
        self.level_height_accessor.get_min_y()
    }

    pub fn get_height(&self) -> i32 {
        self.level_height_accessor.get_height()
    }

    pub fn get_max_y(&self) -> i32 {
        self.level_height_accessor.get_max_y()
    }

    pub fn height_accessor(&self) -> LevelHeightAccessorImpl {
        self.level_height_accessor
    }

    pub fn get_section_index(&self, block_y: i32) -> i32 {
        self.level_height_accessor.get_section_index(block_y)
    }

    pub fn get_biome(&self, x: i32, y: i32, z: i32) -> i32 {
        let clamped_y = y.clamp(self.get_min_y(), self.get_max_y());
        let section_index = self.get_section_index(clamped_y);
        self.sections[section_index as usize].get_biome(
            SectionPos::section_relative(x),
            SectionPos::section_relative(clamped_y),
            SectionPos::section_relative(z),
        )
    }

    /// ProtoChunk.fillNoiseBiomesFromNoise.
    pub fn fill_noise_biomes_from_noise(
        &mut self,
        container_factory: &PalettedContainerFactory,
        noise_biome_resolver: &dyn NoiseBiomeResolver,
    ) {
        if self.noise_biome_chunk.is_none() {
            self.noise_biome_chunk = Some(NoiseBiomeChunk::new(
                self.level_height_accessor,
                self.chunk_pos,
                container_factory,
            ));
        }
        let height_accessor = self.level_height_accessor;
        self.noise_biome_chunk
            .as_mut()
            .expect("just created")
            .fill_sections(container_factory, noise_biome_resolver, height_accessor);
    }

    pub fn noise_biome_chunk(&self) -> Option<&NoiseBiomeChunk> {
        self.noise_biome_chunk.as_ref()
    }

    /// ChunkAccess.fillBiomes: zoomed section biome fill.
    pub fn fill_biomes(&mut self, biome_resolver: &CachedChunkBiomeResolver) {
        let min_x = self.chunk_pos.get_min_block_x();
        let min_z = self.chunk_pos.get_min_block_z();
        for section_y in self.get_min_section_y()..=self.get_max_section_y() {
            let index = self.get_section_index_from_section_y(section_y);
            let min_y = SectionPos::section_to_block_coord(section_y);
            let filled = biome_resolver.fill_section(
                self.sections[index as usize].get_biomes(),
                min_x,
                min_y,
                min_z,
            );
            self.sections[index as usize].set_biomes(filled);
        }
    }

    /// ChunkAccess.collectBiomesInPalette into an ordered set
    /// (first-seen order preserved).
    pub fn collect_biomes_in_palette(&self, output: &mut Vec<i32>) {
        for section in &self.sections {
            section.get_biomes().for_each_in_palette(&mut |biome| {
                if !output.contains(biome) {
                    output.push(*biome);
                }
            });
        }
    }

    pub fn has_primed_heightmap(&self, heightmap_type: Types) -> bool {
        self.heightmaps[heightmap_type.get_id() as usize].is_some()
    }

    pub fn get_or_create_heightmap_unprimed(&mut self, heightmap_type: Types) -> &mut Heightmap {
        let min_y = self.get_min_y();
        let height = self.get_height();
        self.heightmaps[heightmap_type.get_id() as usize]
            .get_or_insert_with(|| Heightmap::new(min_y, height, heightmap_type))
    }

    pub fn heightmap_ref(&self, heightmap_type: Types) -> Option<&Heightmap> {
        self.heightmaps[heightmap_type.get_id() as usize].as_ref()
    }

    pub fn take_heightmap(&mut self, heightmap_type: Types) -> Option<Heightmap> {
        self.heightmaps[heightmap_type.get_id() as usize].take()
    }

    pub fn put_heightmap(&mut self, heightmap: Heightmap) {
        let id = heightmap.heightmap_type().get_id() as usize;
        self.heightmaps[id] = Some(heightmap);
    }

    pub fn get_min_section_y(&self) -> i32 {
        self.level_height_accessor.get_min_section_y()
    }

    pub fn get_max_section_y(&self) -> i32 {
        self.level_height_accessor.get_max_section_y()
    }

    pub fn get_section_index_from_section_y(&self, section_y: i32) -> i32 {
        self.level_height_accessor
            .get_section_index_from_section_y(section_y)
    }

    pub fn get_section_y_from_section_index(&self, section_index: i32) -> i32 {
        self.level_height_accessor
            .get_section_y_from_section_index(section_index)
    }

    pub fn get_sky_light_sources(&self) -> &ChunkSkyLightSources {
        &self.sky_light_sources
    }

    pub fn get_sky_light_sources_mut(&mut self) -> &mut ChunkSkyLightSources {
        &mut self.sky_light_sources
    }

    /// C4: skyLightSources.fillFrom(this) — needs &self sections
    /// plus &mut sources, so it runs on a cloned sources value.
    pub fn fill_sky_light_sources(&mut self, air: &BlockState) {
        let mut sources = self.sky_light_sources.clone();
        sources.fill_from(self, air);
        self.sky_light_sources = sources;
    }

    /// ChunkAccess.findBlocks subset (C4): sections min..max
    /// section Y, maybeHas gate, origin + local scan. OG scan
    /// order is BlockScanUtils.findBlocksInSection (deferred);
    /// order here is y/z/x local ascending — consumers in C4
    /// (block light sources) are order-insensitive queue inserts.
    pub fn find_blocks(
        &self,
        predicate: &dyn Fn(&BlockState) -> bool,
        consumer: &mut dyn FnMut(BlockPos, &BlockState),
    ) {
        for section_y in self.get_min_section_y()..=self.get_max_section_y() {
            let section = self.get_section(self.get_section_index_from_section_y(section_y));
            if section.maybe_has(predicate) {
                let origin = SectionPos::of_chunk_pos(self.chunk_pos, section_y).origin();
                for y in 0..16 {
                    for z in 0..16 {
                        for x in 0..16 {
                            let state = section.get_block_state(x, y, z);
                            if predicate(&state) {
                                consumer(origin.offset(x, y, z), &state);
                            }
                        }
                    }
                }
            }
        }
    }

    /// ChunkAccess.findBlockLightSources: emission != 0.
    pub fn find_block_light_sources(&self, consumer: &mut dyn FnMut(BlockPos, &BlockState)) {
        self.find_blocks(&|state| state.get_light_emission() != 0, consumer);
    }
}
