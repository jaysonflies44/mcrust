//! Port of `net/minecraft/world/level/levelgen/placement/PlacementContext`
//! and the WorldGenLevel surface features use — G8, TESTED_PARTIAL.
//! Decompiled individually 2026-12-31.
//!
//! Decoration boundary (G9 tree bugfix 2026-12-31): the
//! context holds the loaded chunk map, so feature writes
//! spill across chunk borders into loaded neighbours
//! (OG WorldGenRegion behaviour) — trees at a border are
//! no longer halved. Writes/reads into unloaded chunks are
//! omitted/air and counted in DecorationReport. Chunk-alone
//! generation (tests/spawn) decorates a one-chunk map, so
//! border spill is truncated there, counted and stated.

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use super::placed_feature::PlacedFeature;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use crate::net::minecraft::world::level::biome::biome::Biome;
use crate::net::minecraft::world::level::block::blocks::BLOCK_REGISTRATION_ORDER;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::chunk::level_chunk::LevelChunk;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::levelgen::heightmap::Types;
use crate::net::minecraft::world::level::levelgen::vertical_anchor__context::Context;

#[derive(Debug, Default, Clone)]
pub struct DecorationReport {
    /// Configured-feature placement attempts by OG identifier.
    pub attempts: BTreeMap<String, usize>,
    /// Attempts that placed at least one block, by OG identifier.
    pub placed_attempts: BTreeMap<String, usize>,
    /// Blocks placed by starter identifier.
    pub blocks_placed: BTreeMap<String, usize>,
    /// OG block/feature mapped to a starter equivalent, by OG id.
    pub mapped: BTreeMap<String, usize>,
    /// OG block substituted with stone, by OG identifier.
    pub substituted: BTreeMap<String, usize>,
    /// Omitted feature attempts/blocks, by OG identifier or reason.
    pub omitted: BTreeMap<String, usize>,
    /// Writes outside the center chunk XZ (border truncation).
    pub border_writes_omitted: usize,
    /// Reads outside the center chunk XZ (answered air).
    pub border_reads: usize,
}

impl DecorationReport {
    pub fn count(map: &mut BTreeMap<String, usize>, key: &str) {
        *map.entry(key.to_string()).or_insert(0) += 1;
    }

    pub fn count_n(map: &mut BTreeMap<String, usize>, key: &str, n: usize) {
        *map.entry(key.to_string()).or_insert(0) += n;
    }
}

pub struct PlacementContext<'a> {
    /// Loaded chunks decoration may read/write (spill).
    pub chunks: &'a mut HashMap<ChunkPos, LevelChunk>,
    /// Chunk whose decoration is running (origin chunk).
    pub center: ChunkPos,
    pub registries: Rc<BuiltInRegistries>,
    pub biomes: Rc<Vec<Biome>>,
    pub sea_level: i32,
    pub top_feature: Option<String>,
    /// All placed features by identifier (selector subfeatures).
    pub placed_features: Rc<HashMap<String, PlacedFeature>>,
    pub report: &'a mut DecorationReport,
}

impl<'a> PlacementContext<'a> {
    fn center_chunk(&self) -> &LevelChunk {
        &self.chunks[&self.center]
    }

    pub fn vertical_anchor_context(&self) -> Context {
        Context::new(
            self.center_chunk().access().get_min_y(),
            self.center_chunk().access().get_height(),
            self.sea_level,
        )
    }

    pub fn get_min_y(&self) -> i32 {
        self.center_chunk().access().get_min_y()
    }

    pub fn get_max_y(&self) -> i32 {
        self.center_chunk().access().get_max_y()
    }

    pub fn is_outside_build_height(&self, y: i32) -> bool {
        y < self.get_min_y() || y > self.get_max_y()
    }

    fn chunk_at(&self, x: i32, z: i32) -> Option<&LevelChunk> {
        self.chunks
            .get(&ChunkPos::new(x.div_euclid(16), z.div_euclid(16)))
    }

    pub fn get_block_state(&mut self, pos: BlockPos) -> BlockState {
        if self.is_outside_build_height(pos.get_y()) {
            self.report.border_reads += 1;
            return self.registries.default_block().default_block_state();
        }
        match self.chunk_at(pos.get_x(), pos.get_z()) {
            Some(chunk) => chunk.get_block_state_xyz(pos.get_x(), pos.get_y(), pos.get_z()),
            None => {
                self.report.border_reads += 1;
                self.registries.default_block().default_block_state()
            }
        }
    }

    /// Placed block path name at pos ("air" outside chunk).
    pub fn block_name(&mut self, pos: BlockPos) -> &'static str {
        let state = self.get_block_state(pos);
        BLOCK_REGISTRATION_ORDER[state.get_block_id() as usize]
    }

    pub fn is_air(&mut self, pos: BlockPos) -> bool {
        self.get_block_state(pos).is_air()
    }

    /// WorldGenLevel.setBlock subset: starter state placement
    /// with heightmap updates; border/out-of-height writes are
    /// omitted and counted. Returns true if the write landed.
    pub fn set_block(&mut self, pos: BlockPos, state: BlockState) -> bool {
        if self.is_outside_build_height(pos.get_y()) {
            DecorationReport::count(&mut self.report.omitted, "outside_build_height_write");
            return false;
        }
        let key = ChunkPos::new(pos.get_x().div_euclid(16), pos.get_z().div_euclid(16));
        match self.chunks.get_mut(&key) {
            Some(chunk) => {
                chunk.set_block_state(pos, state, 2);
                true
            }
            None => {
                self.report.border_writes_omitted += 1;
                false
            }
        }
    }

    /// Place a starter block by path name; counts the placement.
    pub fn set_block_by_name(&mut self, pos: BlockPos, name: &str) -> bool {
        let Some(block) = self.registries.block_by_name(name) else {
            DecorationReport::count(&mut self.report.omitted, name);
            return false;
        };
        let state = block.default_block_state();
        if self.set_block(pos, state) {
            DecorationReport::count(&mut self.report.blocks_placed, name);
            true
        } else {
            false
        }
    }

    /// WorldGenRegion.getHeight: firstAvailable (chunk
    /// height plus one). Outside the chunk XZ the heightmap
    /// is unknown; answered as minY, counted border read.
    pub fn get_height(&mut self, types: Types, x: i32, z: i32) -> i32 {
        let key = ChunkPos::new(x.div_euclid(16), z.div_euclid(16));
        match self.chunks.get_mut(&key) {
            Some(chunk) => chunk.get_height(types, x & 15, z & 15) + 1,
            None => {
                self.report.border_reads += 1;
                self.get_min_y()
            }
        }
    }

    /// Zoomed section biome id at a block position (clamped to
    /// the chunk XZ for border queries, counted).
    pub fn get_biome(&mut self, pos: BlockPos) -> i32 {
        match self.chunk_at(pos.get_x(), pos.get_z()) {
            Some(chunk) => chunk
                .access()
                .get_biome(pos.get_x(), pos.get_y(), pos.get_z()),
            None => {
                self.report.border_reads += 1;
                let chunk_pos = self.center;
                let x = pos
                    .get_x()
                    .clamp(chunk_pos.get_min_block_x(), chunk_pos.get_max_block_x());
                let z = pos
                    .get_z()
                    .clamp(chunk_pos.get_min_block_z(), chunk_pos.get_max_block_z());
                self.center_chunk().access().get_biome(x, pos.get_y(), z)
            }
        }
    }

    pub fn biome_has_feature(&self, biome_id: i32, placed_feature: &str) -> bool {
        self.biomes
            .get(biome_id as usize)
            .map(|biome| biome.generation.has_feature(placed_feature))
            .unwrap_or(false)
    }
}
