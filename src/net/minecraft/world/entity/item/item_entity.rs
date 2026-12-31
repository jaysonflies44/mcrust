#![allow(clippy::doc_lazy_continuation)]
//! Port of `net/minecraft/world/entity/item/ItemEntity` — G4, TESTED_PARTIAL. Decompiled
//! individually + bytecode-checked 2026-12-31
//! (tools/evidence_g4.py).
//!
//! G4 subset + H merge/pickup exactness pass
//! (decompiled ItemEntity/Player/LivingEntity/Block
//! + javap bytecode, 2026-12-31): size 0.25x0.25,
//! gravity 0.04, air drag 0.98, ground friction =
//! airDrag * block friction, pickupDelay countdown,
//! age++ with discard at 6000 (server), resting
//! move-skip (onGround, horizDistSqr <= 1e-5,
//! (tickCount+id)%4 != 0), mergeWithNeighbours on
//! tickCount % (movedBlock ? 2 : 40) == 0 searching
//! bbox.inflate(0.5,0,0.5), areMergable refusing
//! totals over maxStackSize (no partial merge),
//! smaller stack merging into larger (equal: self
//! into other), pickupDelay=max / age=min
//! inheritance, Player.aiStep pickup area
//! playerBox.inflate(1,0.5,1). OG ItemEntity has NO
//! magnet motion (that is ExperienceOrb.following-
//! Player); velocity is never steered to the player.
//! The onGround y *= -0.5 in OG tick is unreachable
//! on ordinary blocks: Entity.move restitution 0
//! zeroes vel.y on vertical collision first.
//! Deferred: water/lava fluid movement, fire/hurt,
//! thrower, NBT persistence, take-item animation;
//! collision is the starter full-cube subset via
//! CollisionWorld; components/maxStackSize come
//! from ItemStack (currently id-only, max 64).

use crate::net::minecraft::world::entity::entity::CollisionWorld;
use crate::net::minecraft::world::entity::player::inventory::Inventory;
use crate::net::minecraft::world::item::item_stack::ItemStack;
use crate::net::minecraft::world::phys::aabb::Aabb;
use crate::net::minecraft::world::phys::vec3::Vec3;

pub const WIDTH: f32 = 0.25;
pub const HEIGHT: f32 = 0.25;
pub const GRAVITY: f64 = 0.04;
pub const AIR_DRAG: f64 = 0.98;
pub const INFINITE_PICKUP_DELAY: i32 = 32767;
pub const INFINITE_LIFETIME: i32 = -32768;
pub const LIFETIME_TICKS: i32 = 6000;
/// OG LivingEntity.createItemStackToDrop pickup delay
/// (hand drop AND death dropAll randomly=true).
pub const DROP_PICKUP_DELAY: i32 = 40;
/// OG setDefaultPickUpDelay: Block.popResource and
/// Entity.spawnAtLocation (mob/block drops).
pub const DEFAULT_PICKUP_DELAY: i32 = 10;
pub const DEFAULT_HEALTH: i32 = 5;
pub const EYE_HEIGHT: f32 = 0.2125;
pub const FLOAT_HEIGHT: f32 = 0.1;
/// OG merge(to, from, 64) hard cap argument.
pub const MERGE_MAX_COUNT: i32 = 64;

/// Result of OG tryToMerge: which entity emptied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeOutcome {
    None,
    SelfRemoved,
    OtherRemoved,
}

#[derive(Clone, Debug)]
pub struct ItemEntity {
    pub position: Vec3,
    pub position_o: Vec3,
    pub delta_movement: Vec3,
    pub on_ground: bool,
    item: ItemStack,
    pub age: i32,
    pub pickup_delay: i32,
    pub bob_offs: f32,
    pub tick_count: i32,
    pub removed: bool,
    /// OG Entity id (resting move-skip phase).
    pub id: i32,
    /// OG target UUID (only that player may pick up;
    /// merge requires equal targets).
    pub target: Option<u128>,
    pub health: i32,
    /// Set by tick: OG mergeWithNeighbours due this
    /// tick (rate + isMergable, before age++).
    pub merge_due: bool,
}

impl ItemEntity {
    pub fn new(position: Vec3, item: ItemStack) -> Self {
        Self {
            position,
            position_o: position,
            delta_movement: Vec3::ZERO,
            on_ground: false,
            item,
            age: 0,
            pickup_delay: 0,
            bob_offs: 0.0,
            tick_count: 0,
            removed: false,
            id: 0,
            target: None,
            health: DEFAULT_HEALTH,
            merge_due: false,
        }
    }

    /// OG ctor (level,x,y,z,stack): deltaMovement =
    /// (rand*0.2-0.1, 0.2, rand*0.2-0.1), bobOffs =
    /// rand*2PI. Randoms passed in for determinism.
    pub fn new_random_delta(
        position: Vec3,
        item: ItemStack,
        rand_x: f64,
        rand_z: f64,
        bob_rand: f32,
    ) -> Self {
        let mut e = Self::new(position, item);
        e.delta_movement = Vec3::new(rand_x * 0.2 - 0.1, 0.2, rand_z * 0.2 - 0.1);
        e.bob_offs = bob_rand * std::f32::consts::PI * 2.0;
        e
    }

    /// OG Block.popResource: pos = block + 0.5 +
    /// nextDouble(-0.25,0.25) per axis, y -= height/2
    /// (0.125); ctor random delta; pickupDelay 10.
    /// `offsets` are the three nextDouble results,
    /// `delta_rands` the ctor rand_x/rand_z/bob.
    pub fn pop_resource(
        block: (i32, i32, i32),
        item: ItemStack,
        offsets: (f64, f64, f64),
        delta_rands: (f64, f64, f32),
    ) -> Self {
        let pos = Vec3::new(
            block.0 as f64 + 0.5 + offsets.0,
            block.1 as f64 + 0.5 + offsets.1 - HEIGHT as f64 / 2.0,
            block.2 as f64 + 0.5 + offsets.2,
        );
        let mut e = Self::new_random_delta(pos, item, delta_rands.0, delta_rands.1, delta_rands.2);
        e.set_default_pick_up_delay();
        e
    }

    /// OG Entity.spawnAtLocation: at entity pos +
    /// offset, ctor random delta, pickupDelay 10.
    pub fn spawn_at_location(pos: Vec3, item: ItemStack, delta_rands: (f64, f64, f32)) -> Self {
        let mut e = Self::new_random_delta(pos, item, delta_rands.0, delta_rands.1, delta_rands.2);
        e.set_default_pick_up_delay();
        e
    }

    /// OG createItemStackToDrop(randomly=true) —
    /// death dropAll: eyeY-0.3, pickupDelay 40,
    /// pow = rand*0.5, dir = rand*2PI, velocity
    /// (-sin(dir)*pow, 0.2, cos(dir)*pow).
    pub fn dropped_randomly(eye: Vec3, item: ItemStack, pow_rand: f32, dir_rand: f32) -> Self {
        let pow = pow_rand * 0.5;
        let dir = dir_rand * std::f32::consts::PI * 2.0;
        let mut e = Self::new(Vec3::new(eye.x, eye.y - 0.3, eye.z), item);
        e.set_pick_up_delay(DROP_PICKUP_DELAY);
        e.delta_movement = Vec3::new((-dir.sin() * pow) as f64, 0.2, (dir.cos() * pow) as f64);
        e
    }

    /// OG LivingEntity.createItemStackToDrop
    /// (thrownFromHand=false path): spawn eyeY-0.3,
    /// pickupDelay 40, velocity look*0.3 + 0.1 up
    /// plus OG spread: dir = rand*2PI, pow2 =
    /// 0.02*rand, x += cos(dir)*pow2, z +=
    /// sin(dir)*pow2, y += (rand-rand)*0.1. Caller
    /// passes spread = (dir_rad, pow2_rand,
    /// y_rand_diff) for determinism.
    pub fn thrown_from_hand(
        eye: Vec3,
        y_rot_deg: f32,
        x_rot_deg: f32,
        item: ItemStack,
        spread: (f64, f64, f64),
    ) -> Self {
        let sin_x = (x_rot_deg * std::f32::consts::PI / 180.0).sin() as f64;
        let cos_x = (x_rot_deg * std::f32::consts::PI / 180.0).cos() as f64;
        let sin_y = (y_rot_deg * std::f32::consts::PI / 180.0).sin() as f64;
        let cos_y = (y_rot_deg * std::f32::consts::PI / 180.0).cos() as f64;
        let mut entity = Self::new(Vec3::new(eye.x, eye.y - 0.3, eye.z), item);
        entity.set_pick_up_delay(DROP_PICKUP_DELAY);
        let pow2 = 0.02 * spread.1;
        entity.delta_movement = Vec3::new(
            -sin_y * cos_x * 0.3 + spread.0.cos() * pow2,
            -sin_x * 0.3 + 0.1 + spread.2 * 0.1,
            cos_y * cos_x * 0.3 + spread.0.sin() * pow2,
        );
        entity
    }

    pub fn get_item(&self) -> ItemStack {
        self.item
    }
    pub fn set_item(&mut self, item: ItemStack) {
        self.item = item;
    }
    pub fn set_pick_up_delay(&mut self, ticks: i32) {
        self.pickup_delay = ticks;
    }
    pub fn set_default_pick_up_delay(&mut self) {
        self.pickup_delay = DEFAULT_PICKUP_DELAY;
    }
    pub fn set_no_pick_up_delay(&mut self) {
        self.pickup_delay = 0;
    }
    pub fn set_never_pick_up(&mut self) {
        self.pickup_delay = INFINITE_PICKUP_DELAY;
    }
    pub fn set_unlimited_lifetime(&mut self) {
        self.age = INFINITE_LIFETIME;
    }
    pub fn set_extended_lifetime(&mut self) {
        self.age = -6000;
    }
    pub fn make_fake_item(&mut self) {
        self.set_never_pick_up();
        self.age = 5999;
    }
    pub fn set_target(&mut self, target: Option<u128>) {
        self.target = target;
    }
    pub fn has_pickup_delay(&self) -> bool {
        self.pickup_delay > 0
    }
    pub fn get_age(&self) -> i32 {
        self.age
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
    /// OG ItemEntity.getSpin (ageInTicks is
    /// tickCount+partial, NOT age).
    pub fn get_spin(age_in_ticks: f32, bob_offset: f32) -> f32 {
        age_in_ticks / 20.0 + bob_offset
    }
    /// OG ItemEntityRenderer bob: sin(ageInTicks/10
    /// + bobOffs)*0.1 + 0.1 (plus model minOffsetY
    /// + 0.0625 hover in the renderer, deferred).
    pub fn bob_height(age_in_ticks: f32, bob_offset: f32) -> f32 {
        (age_in_ticks / 10.0 + bob_offset).sin() * FLOAT_HEIGHT + FLOAT_HEIGHT
    }
    /// OG Player.aiStep pickup area (non-passenger):
    /// playerBox.inflate(1.0, 0.5, 1.0). Entities
    /// whose bbox intersects it get playerTouch.
    /// No magnet: nothing steers items toward it.
    pub fn player_pickup_area(player_box: Aabb) -> Aabb {
        player_box.inflate(1.0, 0.5, 1.0)
    }
    pub fn in_player_pickup_area(&self, player_box: Aabb) -> bool {
        Self::player_pickup_area(player_box).intersects(self.get_bounding_box())
    }
    /// OG mergeWithNeighbours search box.
    pub fn merge_search_box(&self) -> Aabb {
        self.get_bounding_box().inflate(0.5, 0.0, 0.5)
    }
    pub fn in_merge_range(&self, other: &ItemEntity) -> bool {
        self.merge_search_box().intersects(other.get_bounding_box())
    }

    /// One tick: gravity, axis-separated full-cube
    /// collision move, drag/friction, bounce, age.
    /// Returns false when discarded (empty / age
    /// 6000) so the caller removes it.
    pub fn tick(&mut self, world: &dyn CollisionWorld) -> bool {
        if self.item.is_empty() {
            self.removed = true;
            return false;
        }
        self.tick_count += 1;
        self.position_o = self.position;
        if self.pickup_delay > 0 && self.pickup_delay != INFINITE_PICKUP_DELAY {
            self.pickup_delay -= 1;
        }
        self.delta_movement.y -= GRAVITY;
        // OG resting shortcut: onGround, horizontal
        // speed sqr <= 1e-5 and (tickCount+id)%4 != 0
        // skips move+drag entirely (gravity above has
        // already accumulated into deltaMovement).
        let horiz_sqr = self.delta_movement.x * self.delta_movement.x
            + self.delta_movement.z * self.delta_movement.z;
        let resting = self.on_ground && horiz_sqr <= 1.0e-5 && (self.tick_count + self.id) % 4 != 0;
        if !resting {
            // Axis-separated move against full cubes
            // (starter collision subset; OG Entity.move).
            let half = WIDTH as f64 / 2.0;
            let mut pos = self.position;
            let mut vel = self.delta_movement;
            // Y first when falling onto ground is handled
            // by per-axis clamp below in x/y/z order with
            // on_ground from downward Y collision.
            let mut on_ground = false;
            for axis in 0..3 {
                let delta = [vel.x, vel.y, vel.z][axis];
                if delta == 0.0 {
                    continue;
                }
                let mut next = pos;
                match axis {
                    0 => next.x += delta,
                    1 => next.y += delta,
                    _ => next.z += delta,
                }
                let min = Vec3::new(next.x - half, next.y, next.z - half);
                let max = Vec3::new(next.x + half, next.y + HEIGHT as f64, next.z + half);
                let mut blocked = false;
                let mut clamp_to: Option<f64> = None;
                for bx in min.x.floor() as i32..=(max.x - 1e-7).floor() as i32 {
                    for by in min.y.floor() as i32..=(max.y - 1e-7).floor() as i32 {
                        for bz in min.z.floor() as i32..=(max.z - 1e-7).floor() as i32 {
                            if world.is_solid(bx, by, bz) {
                                blocked = true;
                                let face = match (axis, delta > 0.0) {
                                    (0, true) => bx as f64 - half,
                                    (0, false) => bx as f64 + 1.0 + half,
                                    (1, true) => by as f64 - HEIGHT as f64,
                                    (1, false) => by as f64 + 1.0,
                                    (2, true) => bz as f64 - half,
                                    _ => bz as f64 + 1.0 + half,
                                };
                                clamp_to = Some(match clamp_to {
                                    None => face,
                                    Some(prev) => {
                                        if delta > 0.0 {
                                            prev.min(face)
                                        } else {
                                            prev.max(face)
                                        }
                                    }
                                });
                            }
                        }
                    }
                }
                if blocked {
                    if let Some(face) = clamp_to {
                        match axis {
                            0 => {
                                next.x = face;
                                vel.x = 0.0;
                            }
                            1 => {
                                next.y = face;
                                if delta < 0.0 {
                                    on_ground = true;
                                }
                                vel.y = 0.0;
                            }
                            _ => {
                                next.z = face;
                                vel.z = 0.0;
                            }
                        }
                    }
                }
                pos = next;
            }
            self.position = pos;
            self.on_ground = on_ground;
            let ground_friction = if on_ground {
                let below_x = pos.x.floor() as i32;
                let below_y = (pos.y - 0.01).floor() as i32;
                let below_z = pos.z.floor() as i32;
                AIR_DRAG * world.block_friction(below_x, below_y, below_z) as f64
            } else {
                AIR_DRAG
            };
            vel.x *= ground_friction;
            vel.y *= AIR_DRAG;
            vel.z *= ground_friction;
            // OG onGround vel.y *= -0.5 here is dead on
            // ordinary blocks (move restitution zeroes
            // vel.y on vertical collision, as above).
            self.delta_movement = vel;
        }
        // OG merge scheduling, before age++: rate 2
        // if the block position changed this tick,
        // else 40; due on tickCount % rate == 0.
        let moved = self.position_o.x.floor() != self.position.x.floor()
            || self.position_o.y.floor() != self.position.y.floor()
            || self.position_o.z.floor() != self.position.z.floor();
        let rate = if moved { 2 } else { 40 };
        self.merge_due = self.tick_count % rate == 0 && self.is_mergable();
        if self.age != INFINITE_LIFETIME {
            self.age += 1;
            if self.age >= LIFETIME_TICKS {
                self.removed = true;
                return false;
            }
        }
        true
    }

    /// OG playerTouch: pickupDelay == 0, target
    /// null or == player UUID, inventory.add (which
    /// mutates the stack; leftover stays). Returns
    /// true when any items were taken.
    pub fn player_touch(&mut self, inventory: &mut Inventory) -> bool {
        self.player_touch_as(inventory, None)
    }
    pub fn player_touch_as(
        &mut self,
        inventory: &mut Inventory,
        player_uuid: Option<u128>,
    ) -> bool {
        if self.pickup_delay != 0 || self.item.is_empty() {
            return false;
        }
        if let Some(target) = self.target {
            if player_uuid != Some(target) {
                return false;
            }
        }
        let before = self.item.get_count();
        let mut stack = self.item;
        inventory.add(&mut stack);
        self.item = if stack.is_empty() {
            ItemStack::EMPTY
        } else {
            stack
        };
        if self.item.is_empty() {
            self.removed = true;
        }
        self.item.get_count() < before
    }

    /// OG isMergable.
    pub fn is_mergable(&self) -> bool {
        !self.removed
            && self.pickup_delay != INFINITE_PICKUP_DELAY
            && self.age != INFINITE_LIFETIME
            && self.age < LIFETIME_TICKS
            && self.item.get_count() < self.item.get_max_stack_size()
    }

    /// OG areMergable: total over maxStackSize
    /// refuses the merge entirely (no partial).
    pub fn are_mergable(a: &ItemStack, b: &ItemStack) -> bool {
        if a.get_count() + b.get_count() > b.get_max_stack_size() {
            return false;
        }
        ItemStack::is_same_item_same_components(a, b)
    }

    /// OG merge(to, from, maxCount): delta =
    /// min(min(to.max, maxCount) - to.count,
    /// from.count); from shrinks by delta.
    pub fn merge_stacks(to: &ItemStack, from: &mut ItemStack, max_count: i32) -> ItemStack {
        let delta = (to.get_max_stack_size().min(max_count) - to.get_count()).min(from.get_count());
        let new_to = to.copy_with_count(to.get_count() + delta);
        from.shrink(delta);
        new_to
    }

    fn merge_from(&mut self, from: &mut ItemEntity) {
        let mut from_stack = from.item;
        let new_to = Self::merge_stacks(&self.item, &mut from_stack, MERGE_MAX_COUNT);
        self.item = new_to;
        from.item = if from_stack.is_empty() {
            ItemStack::EMPTY
        } else {
            from_stack
        };
        self.pickup_delay = self.pickup_delay.max(from.pickup_delay);
        self.age = self.age.min(from.age);
        if from.item.is_empty() {
            from.removed = true;
        }
    }

    /// OG tryToMerge: equal targets + areMergable;
    /// smaller stack merges into larger, equal or
    /// larger other means self merges into other.
    /// Caller gates on merge_due + in_merge_range
    /// (OG mergeWithNeighbours) and removes whichever
    /// entity emptied.
    pub fn try_to_merge(&mut self, other: &mut ItemEntity) -> MergeOutcome {
        if !self.is_mergable() || !other.is_mergable() {
            return MergeOutcome::None;
        }
        if self.target != other.target || !Self::are_mergable(&self.item, &other.item) {
            return MergeOutcome::None;
        }
        if other.item.get_count() < self.item.get_count() {
            self.merge_from(other);
            if other.removed {
                MergeOutcome::OtherRemoved
            } else {
                MergeOutcome::None
            }
        } else {
            other.merge_from(self);
            if self.removed {
                MergeOutcome::SelfRemoved
            } else {
                MergeOutcome::None
            }
        }
    }
}
