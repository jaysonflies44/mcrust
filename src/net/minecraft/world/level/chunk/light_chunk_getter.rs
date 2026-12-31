//! Port of `net/minecraft/world/level/chunk/LightChunkGetter` —
//! C4, TESTED_PARTIAL. Decompiled + bytecode-checked 2026-12-30:
//! getChunkForLighting(x, z), onLightUpdate(layer, pos) default
//! no-op, getLevel() (height accessor here; BlockGetter surface
//! lands with Level). LightChunks is the playable-area chunk map
//! implementing it (adaptation: OG getter is the chunk source).

use std::cell::RefCell;
use std::collections::HashMap;

use super::level_chunk::LevelChunk;
use crate::net::minecraft::core::section_pos::SectionPos;
use crate::net::minecraft::world::level::chunk_pos::ChunkPos;
use crate::net::minecraft::world::level::level_height_accessor::LevelHeightAccessorImpl;
use crate::net::minecraft::world::level::light_layer::LightLayer;

pub trait LightChunkGetter {
    fn get_chunk_for_lighting(&self, x: i32, z: i32) -> Option<&LevelChunk>;
    fn on_light_update(&self, _layer: LightLayer, _pos: SectionPos) {}
    fn get_level(&self) -> LevelHeightAccessorImpl;
}

/// Playable-area chunks keyed by ChunkPos + level height.
#[derive(Clone)]
pub struct LightChunks {
    pub chunks: HashMap<ChunkPos, LevelChunk>,
    pub height_accessor: LevelHeightAccessorImpl,
    /// C7: sections reported via onLightUpdate since last drain
    /// (remesh set for edits; OG client rebuilds these sections).
    pub light_dirty: RefCell<Vec<SectionPos>>,
}

impl LightChunks {
    pub fn new(height_accessor: LevelHeightAccessorImpl) -> Self {
        Self {
            chunks: HashMap::new(),
            height_accessor,
            light_dirty: RefCell::new(Vec::new()),
        }
    }
}

impl LightChunkGetter for LightChunks {
    fn get_chunk_for_lighting(&self, x: i32, z: i32) -> Option<&LevelChunk> {
        self.chunks.get(&ChunkPos::new(x, z))
    }

    fn on_light_update(&self, _layer: LightLayer, pos: SectionPos) {
        self.light_dirty.borrow_mut().push(pos);
    }
    fn get_level(&self) -> LevelHeightAccessorImpl {
        self.height_accessor
    }
}
