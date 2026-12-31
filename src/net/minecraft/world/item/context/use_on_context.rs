//! Port of `net/minecraft/world/item/context/UseOnContext` —
//! C7, TESTED_PARTIAL (evidence_c7.py). Subset: clicked pos /
//! face / hit location / held item id; player/level/hand
//! references are caller-side in this port.

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::world::phys::block_hit_result::BlockHitResult;
use crate::net::minecraft::world::phys::vec3::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct UseOnContext {
    hit: BlockHitResult,
    item_id: i32,
}

impl UseOnContext {
    pub fn new(hit: BlockHitResult, item_id: i32) -> Self {
        Self { hit, item_id }
    }
    pub fn get_clicked_pos(&self) -> BlockPos {
        self.hit.get_block_pos()
    }
    pub fn get_clicked_face(&self) -> Direction {
        self.hit.get_direction()
    }
    pub fn get_click_location(&self) -> Vec3 {
        self.hit.get_location()
    }
    pub fn get_item_id(&self) -> i32 {
        self.item_id
    }
    pub fn get_hit_result(&self) -> BlockHitResult {
        self.hit
    }
}
