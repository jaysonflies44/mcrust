//! Port of `net/minecraft/world/entity/item/FallingBlockEntity`
//! — C7, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-30 (evidence_c7.py): size
//! 0.98x0.98, spawns at block centre x/z and block y, gravity
//! 0.04, air drag 0.98, timeouts time>100 out of height and
//! time>600. Landing subset (stated): when the entity bottom
//! enters a non-free cell it places at the cell above if
//! replaceable and supported, else the caller drops the item
//! (I3: OG spawnAtLocation ItemEntity). Full collision/landing
//! velocity multiplier (0.7,-0.5,0.7) deferred with entity
//! collision for non-player entities.

use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::phys::aabb::Aabb;
use crate::net::minecraft::world::phys::vec3::Vec3;

pub const WIDTH: f32 = 0.98;
pub const HEIGHT: f32 = 0.98;
pub const GRAVITY: f64 = 0.04;
pub const AIR_DRAG: f64 = 0.98;

#[derive(Clone, Debug)]
pub struct FallingBlockEntity {
    pub position: Vec3,
    pub delta_movement: Vec3,
    pub block_state: BlockState,
    pub time: i32,
}

impl FallingBlockEntity {
    pub fn new(pos: BlockPos, block_state: BlockState) -> Self {
        Self {
            position: Vec3::new(
                pos.get_x() as f64 + 0.5,
                pos.get_y() as f64,
                pos.get_z() as f64 + 0.5,
            ),
            delta_movement: Vec3::ZERO,
            block_state,
            time: 0,
        }
    }
    pub fn get_bounding_box(&self) -> Aabb {
        let half = WIDTH as f64 / 2.0;
        Aabb::new(
            self.position.x - half,
            self.position.y,
            self.position.z - half,
            self.position.x + half,
            self.position.y + HEIGHT as f64,
            self.position.z + half,
        )
    }
    /// One tick of falling physics; returns the cell the bottom
    /// entered when it lands on a non-free block, else None.
    pub fn tick_fall(&mut self, is_free_at: &dyn Fn(BlockPos) -> bool) -> Option<BlockPos> {
        self.time += 1;
        self.delta_movement.y -= GRAVITY;
        self.position = self.position.add(self.delta_movement);
        self.delta_movement = self.delta_movement.scale(AIR_DRAG);
        let cell = BlockPos::containing(self.position.x, self.position.y, self.position.z);
        if !is_free_at(cell) {
            return Some(cell.above());
        }
        None
    }
    pub fn timed_out(&self, min_y: i32) -> bool {
        self.time > 600 || (self.time > 100 && self.position.y < min_y as f64)
    }
}
