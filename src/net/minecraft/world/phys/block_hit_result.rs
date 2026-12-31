//! Port of `net/minecraft/world/phys/BlockHitResult` — C7,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c7.py). STREAM_CODEC deferred
//! (Phase 12 networking).

use super::hit_result::HitResult;
use super::hit_result__type_::HitResultType;
use super::vec3::Vec3;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockHitResult {
    pub hit: HitResult,
    direction: Direction,
    block_pos: BlockPos,
    miss: bool,
    inside: bool,
    world_border_hit: bool,
}

impl BlockHitResult {
    pub fn miss(location: Vec3, direction: Direction, pos: BlockPos) -> Self {
        Self {
            hit: HitResult::new(location),
            direction,
            block_pos: pos,
            miss: true,
            inside: false,
            world_border_hit: false,
        }
    }
    pub fn new(location: Vec3, direction: Direction, pos: BlockPos, inside: bool) -> Self {
        Self::with_border(location, direction, pos, inside, false)
    }
    pub fn with_border(
        location: Vec3,
        direction: Direction,
        pos: BlockPos,
        inside: bool,
        world_border_hit: bool,
    ) -> Self {
        Self {
            hit: HitResult::new(location),
            direction,
            block_pos: pos,
            miss: false,
            inside,
            world_border_hit,
        }
    }
    pub fn with_direction(&self, direction: Direction) -> Self {
        Self { direction, ..*self }
    }
    pub fn with_position(&self, block_pos: BlockPos) -> Self {
        Self { block_pos, ..*self }
    }
    pub fn hit_border(&self) -> Self {
        Self {
            world_border_hit: true,
            ..*self
        }
    }
    pub fn get_block_pos(&self) -> BlockPos {
        self.block_pos
    }
    pub fn get_direction(&self) -> Direction {
        self.direction
    }
    pub fn get_type(&self) -> HitResultType {
        if self.miss {
            HitResultType::Miss
        } else {
            HitResultType::Block
        }
    }
    pub fn is_miss(&self) -> bool {
        self.miss
    }
    pub fn is_inside(&self) -> bool {
        self.inside
    }
    pub fn is_world_border_hit(&self) -> bool {
        self.world_border_hit
    }
    pub fn get_location(&self) -> Vec3 {
        self.hit.location
    }
}
