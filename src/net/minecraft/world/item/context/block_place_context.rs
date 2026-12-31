//! Port of `net/minecraft/world/item/context/BlockPlaceContext`
//! — C7, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-30 (evidence_c7.py):
//! relativePos = hitPos.relative(hitFace); replaceClicked is a
//! constructor snapshot of clicked-state canBeReplaced;
//! getClickedPos = replaceClicked ? hitPos : relativePos;
//! canPlace checks canBeReplaced at the placement pos.

use super::use_on_context::UseOnContext;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::world::phys::block_hit_result::BlockHitResult;

#[derive(Clone, Copy, Debug)]
pub struct BlockPlaceContext {
    use_on: UseOnContext,
    relative_pos: BlockPos,
    replace_clicked: bool,
}

impl BlockPlaceContext {
    pub fn new(hit: BlockHitResult, item_id: i32, replace_clicked: bool) -> Self {
        let relative_pos = hit.get_block_pos().relative(hit.get_direction());
        Self {
            use_on: UseOnContext::new(hit, item_id),
            relative_pos,
            replace_clicked,
        }
    }
    pub fn get_clicked_pos(&self) -> BlockPos {
        if self.replace_clicked {
            self.use_on.get_clicked_pos()
        } else {
            self.relative_pos
        }
    }
    pub fn get_relative_pos(&self) -> BlockPos {
        self.relative_pos
    }
    pub fn replacing_clicked_on_block(&self) -> bool {
        self.replace_clicked
    }
    pub fn get_clicked_face(&self) -> Direction {
        self.use_on.get_clicked_face()
    }
    pub fn get_item_id(&self) -> i32 {
        self.use_on.get_item_id()
    }
    /// OG canPlace(): placement-pos state canBeReplaced(this).
    pub fn can_place(&self, placement_state_replaceable: bool) -> bool {
        placement_state_replaceable
    }
}
