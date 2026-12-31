//! Port of `net/minecraft/world/level/LevelHeightAccessor` — C2,
//! TESTED_PARTIAL.
//!
//! Decompiled individually 2026-12-30. Interface defaults:
//! getMaxY = minY + height - 1; getSectionsCount = maxSectionY -
//! minSectionY + 1; section Y via SectionPos.blockToSectionCoord;
//! getSectionIndexFromSectionY = sectionY - minSectionY.
//! `create(minY, height)` anonymous impl is the concrete struct here.

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::section_pos::SectionPos;

pub trait LevelHeightAccessor {
    fn get_height(&self) -> i32;
    fn get_min_y(&self) -> i32;

    fn get_max_y(&self) -> i32 {
        self.get_min_y() + self.get_height() - 1
    }

    fn get_sections_count(&self) -> i32 {
        self.get_max_section_y() - self.get_min_section_y() + 1
    }

    fn get_min_section_y(&self) -> i32 {
        SectionPos::block_to_section_coord(self.get_min_y())
    }

    fn get_max_section_y(&self) -> i32 {
        SectionPos::block_to_section_coord(self.get_max_y())
    }

    fn is_inside_build_height_pos(&self, pos: BlockPos) -> bool {
        self.is_inside_build_height(pos.get_y())
    }

    fn is_inside_build_height(&self, block_y: i32) -> bool {
        block_y >= self.get_min_y() && block_y <= self.get_max_y()
    }

    fn is_outside_build_height_pos(&self, pos: BlockPos) -> bool {
        self.is_outside_build_height(pos.get_y())
    }

    fn is_outside_build_height(&self, block_y: i32) -> bool {
        block_y < self.get_min_y() || block_y > self.get_max_y()
    }

    fn get_section_index(&self, block_y: i32) -> i32 {
        self.get_section_index_from_section_y(SectionPos::block_to_section_coord(block_y))
    }

    fn get_section_index_from_section_y(&self, section_y: i32) -> i32 {
        section_y - self.get_min_section_y()
    }

    fn get_section_y_from_section_index(&self, section_index: i32) -> i32 {
        section_index + self.get_min_section_y()
    }
}

/// Concrete `LevelHeightAccessor.create(minY, height)` value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LevelHeightAccessorImpl {
    min_y: i32,
    height: i32,
}

impl LevelHeightAccessorImpl {
    pub fn create(min_y: i32, height: i32) -> Self {
        Self { min_y, height }
    }
}

impl LevelHeightAccessor for LevelHeightAccessorImpl {
    fn get_height(&self) -> i32 {
        self.height
    }

    fn get_min_y(&self) -> i32 {
        self.min_y
    }
}
