//! Port of `net/minecraft/world/level/levelgen/NoiseColumn` — C3b,
//! TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30.
//!
//! OG column entries are BlockStates with two sentinels:
//! `SOLID = null` (material rule decides the real block) and
//! `AIR = Blocks.AIR.defaultBlockState()`; anything else is a fluid
//! state from the aquifer. The starter set has no water/lava block
//! definitions (BASE_GAME_SCOPE), so fluid entries carry their
//! block identifier (`ColumnBlock::Fluid`) — the substance decision
//! is OG-exact, only final placement omits fluids (recorded known
//! difference, fluids Phase 9).

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::dimension::dimension_type::DimensionType;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColumnBlock {
    /// OG `NoiseColumn.AIR`.
    Air,
    /// OG `NoiseColumn.SOLID` (null marker).
    Solid,
    /// OG fluid BlockState (water/lava default state), by block id.
    Fluid(Identifier),
}

impl ColumnBlock {
    pub fn is_air(&self) -> bool {
        matches!(self, ColumnBlock::Air)
    }

    pub fn is_solid(&self) -> bool {
        matches!(self, ColumnBlock::Solid)
    }

    pub fn fluid_id(&self) -> Option<&Identifier> {
        match self {
            ColumnBlock::Fluid(id) => Some(id),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct NoiseColumn {
    min_block_y: i32,
    pub blocks: Vec<ColumnBlock>,
    pub fluid_updates: Vec<bool>,
    pub top_index_y: i32,
    pub surface_gradient_x: i32,
    pub surface_gradient_z: i32,
}

impl NoiseColumn {
    pub fn new(min_block_y: i32, size_y: i32) -> NoiseColumn {
        NoiseColumn {
            min_block_y,
            blocks: vec![ColumnBlock::Air; size_y as usize],
            fluid_updates: vec![false; size_y as usize],
            top_index_y: -1,
            surface_gradient_x: 0,
            surface_gradient_z: 0,
        }
    }

    pub fn min_block_y(&self) -> i32 {
        self.min_block_y
    }

    pub fn size_y(&self) -> i32 {
        self.blocks.len() as i32
    }

    pub fn block_y(&self, index_y: i32) -> i32 {
        index_y + self.min_block_y
    }

    pub fn get_block_for_index(&self, index_y: i32) -> &ColumnBlock {
        &self.blocks[index_y as usize]
    }

    pub fn schedule_fluid_update_for_index(&self, index_y: i32) -> bool {
        self.fluid_updates[index_y as usize]
    }

    pub fn get_ceiling_below_index(&self, index_y: i32) -> i32 {
        let mut probe_y = index_y - 1;
        while probe_y >= 0 {
            if !self.get_block_for_index(probe_y).is_solid() {
                return probe_y + 1;
            }
            probe_y -= 1;
        }
        DimensionType::WAY_BELOW_MIN_Y
    }

    pub fn top_index_y(&self) -> i32 {
        self.top_index_y
    }

    fn set_non_empty_block(&mut self, block_y: i32, block: ColumnBlock) {
        if block.is_air() {
            panic!("Cannot set air");
        }
        let index_y = block_y - self.min_block_y;
        self.blocks[index_y as usize] = block;
        self.top_index_y = self.top_index_y.max(index_y);
    }

    pub fn set_solid(&mut self, block_y: i32) {
        self.set_non_empty_block(block_y, ColumnBlock::Solid);
    }

    pub fn set_fluid(&mut self, block_y: i32, block: ColumnBlock) {
        self.set_non_empty_block(block_y, block);
    }

    pub fn get_block(&self, block_y: i32) -> ColumnBlock {
        let index_y = block_y - self.min_block_y;
        if index_y >= 0 && (index_y as usize) < self.blocks.len() {
            self.blocks[index_y as usize].clone()
        } else {
            ColumnBlock::Air
        }
    }

    pub fn is_solid(&self, block_y: i32) -> bool {
        self.get_block(block_y).is_solid()
    }

    pub fn is_empty(&self, block_y: i32) -> bool {
        self.get_block(block_y).is_air()
    }

    pub fn find_top_solid_block_y(&self) -> i32 {
        let mut index_y = self.top_index_y;
        while index_y >= 0 {
            if self.get_block_for_index(index_y).is_solid() {
                return self.min_block_y + index_y;
            }
            index_y -= 1;
        }
        self.min_block_y - 1
    }

    pub fn top_block_y(&self) -> i32 {
        self.min_block_y + self.top_index_y
    }

    pub fn max_block_y(&self) -> i32 {
        self.min_block_y + self.blocks.len() as i32 - 1
    }

    pub fn surface_gradient_x(&self) -> i32 {
        self.surface_gradient_x
    }

    pub fn surface_gradient_z(&self) -> i32 {
        self.surface_gradient_z
    }
}
