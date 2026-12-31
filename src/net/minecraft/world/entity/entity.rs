//! Partial port of `net/minecraft/world/entity/Entity` — C6,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c6.py). Subset: position/velocity
//! (deltaMovement), yaw/pitch with OG pitch clamp, bounding box
//! from dimensions, move(MoverType, delta) collision subset
//! (collide + step-up candidates + collision flags + onGround +
//! fallDistance accumulation), moveRelative/getInputVector,
//! getBlockPosBelowThatAffectsMyMovement (getOnPos(0.500001F)).
//! G10: lava tracker (inLava/eyeInLava/height), lava
//! currents (slow flow scale), fall-distance multiplier
//! 0.5, remainingFireTicks + ignite/clearFire/lavaIgnite
//! state (damage tick in local_player.rs).
//! G11: Pose (DATA_POSE subset) + Player
//! .maybeBackOffFromEdge sneak edge back-off in move
//! (step 0.05, canFallAtLeast/isAboveGround exact).
//! Everything else (synched data, passengers, portals,
//! sounds, interpolation handler, bounce/restitution)
//! deferred — see ledger accounting.
//!
//! World access is through the `CollisionWorld` trait (platform
//! glue supplies block states); OG Level.getBlockCollisions for
//! the starter set yields full-cube shapes for hasCollision
//! blocks and empty for air (BlockBehaviour.getCollisionShape).

use super::mover_type::MoverType;
use super::pose::Pose;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::material::fluid::Fluid;
use crate::net::minecraft::world::level::material::fluid_state::FluidState;
use crate::net::minecraft::world::phys::aabb::Aabb;
use crate::net::minecraft::world::phys::shapes::shapes;
use crate::net::minecraft::world::phys::shapes::voxel_shape::VoxelShape;
use crate::net::minecraft::world::phys::vec3::Vec3;

/// OG Entity.getMaxAirSupply() constant.
pub const MAX_AIR_SUPPLY: i32 = 300;

/// Block access the movement code needs. `solid` = collision
/// shape is the full cube (starter scope); `friction` =
/// Block.getFriction of the block at the position.
pub trait CollisionWorld {
    fn is_solid(&self, x: i32, y: i32, z: i32) -> bool;
    fn block_friction(&self, x: i32, y: i32, z: i32) -> f32;
    /// Whether a chunk exists at the position (OG
    /// Level.hasChunkAt gate in travelInAir gravity).
    fn has_chunk_at(&self, x: i32, z: i32) -> bool {
        let _ = (x, z);
        true
    }
    fn min_y(&self) -> i32 {
        -64
    }
    /// G9: fluid state at a block (empty default).
    fn fluid_state(&self, x: i32, y: i32, z: i32) -> FluidState {
        let _ = (x, y, z);
        FluidState::empty()
    }
    /// G9: BlockTags.BLOCKS_FLUID_FLOW at a block
    /// (starter: full-cube collision blocks).
    fn blocks_fluid_flow(&self, x: i32, y: i32, z: i32) -> bool {
        self.is_solid(x, y, z)
    }
    /// G9: isFaceSturdy(direction) starter form
    /// (full-cube collision blocks are sturdy all faces).
    fn face_sturdy(&self, x: i32, y: i32, z: i32, direction: Direction) -> bool {
        let _ = direction;
        self.is_solid(x, y, z)
    }
}

#[derive(Clone, Debug)]
pub struct Entity {
    pub position: Vec3,
    /// Previous-tick position (OG xo/yo/zo) for render
    /// interpolation (partial tick).
    pub position_o: Vec3,
    pub delta_movement: Vec3,
    pub y_rot: f32,
    pub x_rot: f32,
    pub y_rot_o: f32,
    pub x_rot_o: f32,
    pub width: f32,
    pub height: f32,
    pub eye_height: f32,
    pub on_ground: bool,
    pub horizontal_collision: bool,
    pub vertical_collision: bool,
    pub vertical_collision_below: bool,
    pub minor_horizontal_collision: bool,
    pub fall_distance: f64,
    pub tick_count: i32,
    /// G3 OG Entity airSupply (DATA_AIR_SUPPLY_ID), default
    /// getMaxAirSupply() = 300. Drowning tick is G9 (water);
    /// state + HUD bubble code path land in G3.
    pub air_supply: i32,
    /// G3 OG Entity.invulnerableTime (spawn protection);
    /// decremented per tick, persisted when > 0.
    pub invulnerable_time: i32,
    /// G3: fallDistance captured at landing for the OG
    /// checkFallDamage -> Block.fallOn -> causeFallDamage
    /// chain, consumed by the player tick. OG runs it inside
    /// move(); the in-process player consumes it the same
    /// tick after movement (stated adaptation).
    pub pending_fall_distance: f64,
    /// G9 EntityFluidInteraction tracker (water): height
    /// above feet, eyesInside, wasInFluid for splash edge.
    pub fluid_height: f64,
    pub in_water: bool,
    pub eye_in_water: bool,
    pub was_in_water: bool,
    /// G10 EntityFluidInteraction tracker (lava).
    pub lava_height: f64,
    pub in_lava: bool,
    pub eye_in_lava: bool,
    pub was_in_lava: bool,
    /// G10 OG Entity.remainingFireTicks (saved as the
    /// short "Fire"); > 0 = on fire.
    pub remaining_fire_ticks: i32,
    /// G9 OG Entity.swimming (updateSwimming) + swimAmount
    /// animation approach (+-0.09/tick).
    pub swimming: bool,
    pub swim_amount: f32,
    pub swim_amount_o: f32,
    /// G11 OG Entity pose (DATA_POSE); dimensions/eye
    /// follow Avatar.getDefaultDimensions(pose).
    pub pose: Pose,
    /// G11 Player.isStayingOnGroundSurface (shift key,
    /// not flying), set by LocalPlayer each tick
    /// for maybeBackOffFromEdge. OG reads the player
    /// fields directly; composition here, stated.
    pub staying_on_ground_surface: bool,
}

impl Entity {
    pub fn new(position: Vec3, width: f32, height: f32, eye_height: f32) -> Self {
        Self {
            position,
            position_o: position,
            delta_movement: Vec3::ZERO,
            y_rot: 0.0,
            x_rot: 0.0,
            y_rot_o: 0.0,
            x_rot_o: 0.0,
            width,
            height,
            eye_height,
            on_ground: false,
            horizontal_collision: false,
            vertical_collision: false,
            vertical_collision_below: false,
            minor_horizontal_collision: false,
            fall_distance: 0.0,
            tick_count: 0,
            air_supply: MAX_AIR_SUPPLY,
            invulnerable_time: 0,
            pending_fall_distance: 0.0,
            fluid_height: 0.0,
            in_water: false,
            eye_in_water: false,
            was_in_water: false,
            lava_height: 0.0,
            in_lava: false,
            eye_in_lava: false,
            was_in_lava: false,
            remaining_fire_ticks: 0,
            swimming: false,
            swim_amount: 0.0,
            swim_amount_o: 0.0,
            pose: Pose::Standing,
            staying_on_ground_surface: false,
        }
    }

    /// OG Entity.hasPose / isCrouching / isVisuallySwimming.
    pub fn has_pose(&self, pose: Pose) -> bool {
        self.pose == pose
    }
    pub fn is_crouching(&self) -> bool {
        self.has_pose(Pose::Crouching)
    }
    pub fn is_visually_swimming(&self) -> bool {
        self.has_pose(Pose::Swimming)
    }

    pub fn get_x(&self) -> f64 {
        self.position.x
    }
    pub fn get_y(&self) -> f64 {
        self.position.y
    }
    pub fn get_z(&self) -> f64 {
        self.position.z
    }
    pub fn get_eye_y(&self) -> f64 {
        self.position.y + self.eye_height as f64
    }
    pub fn get_eye_position(&self) -> Vec3 {
        Vec3::new(self.position.x, self.get_eye_y(), self.position.z)
    }
    /// OG EntityDimensions.makeBoundingBox: width/2 around x/z,
    /// feet at position.y.
    pub fn get_bounding_box(&self) -> Aabb {
        let half = self.width as f64 / 2.0;
        Aabb::new(
            self.position.x - half,
            self.position.y,
            self.position.z - half,
            self.position.x + half,
            self.position.y + self.height as f64,
            self.position.z + half,
        )
    }
    pub fn set_pos(&mut self, pos: Vec3) {
        self.position = pos;
    }
    pub fn set_delta_movement(&mut self, v: Vec3) {
        self.delta_movement = v;
    }
    pub fn add_delta_movement(&mut self, v: Vec3) {
        self.delta_movement = self.delta_movement.add(v);
    }
    /// OG absSnapRotationTo: yaw % 360, pitch clamped +-90.
    pub fn set_rotation(&mut self, y_rot: f32, x_rot: f32) {
        self.y_rot = y_rot % 360.0;
        self.x_rot = x_rot.clamp(-90.0, 90.0) % 360.0;
    }
    pub fn on_ground(&self) -> bool {
        self.on_ground
    }
    pub fn reset_fall_distance(&mut self) {
        self.fall_distance = 0.0;
    }
    /// OG getMaxAirSupply() = 300.
    pub fn get_max_air_supply(&self) -> i32 {
        MAX_AIR_SUPPLY
    }
    pub fn get_air_supply(&self) -> i32 {
        self.air_supply
    }
    pub fn set_air_supply(&mut self, supply: i32) {
        self.air_supply = supply;
    }
    /// OG isInvulnerable(): invulnerableTime > 0 (subset;
    /// permanentlyInvulnerable flag deferred).
    pub fn is_invulnerable(&self) -> bool {
        self.invulnerable_time > 0
    }
    /// OG getOnPos(offset): block containing
    /// (x, minY - offset, z) of the bounding box... traced:
    /// getBlockPosBelowThatAffectsMyMovement = getOnPos(0.500001F)
    /// whose y is floor(minY - 0.500001F) when not exactly on a
    /// block boundary handled by OG supporting-block logic;
    /// starter-scope form below.
    pub fn block_pos_below(&self) -> (i32, i32, i32) {
        let bb = self.get_bounding_box();
        (
            self.position.x.floor() as i32,
            (bb.min_y - 0.500001).floor() as i32,
            self.position.z.floor() as i32,
        )
    }

    /// OG Entity.move subset (MoverType.SELF path): collide,
    /// apply, set collision flags/onGround, accumulate
    /// fallDistance, zero velocity components that collided
    /// (restituteMovementAfterCollisions with restitution 0 for
    /// starter blocks; bounce deferred).
    pub fn move_entity(
        &mut self,
        world: &dyn CollisionWorld,
        _mover: MoverType,
        delta: Vec3,
        max_up_step: f32,
    ) {
        // G11 OG Entity.move: delta =
        // maybeBackOffFromEdge(delta, moverType) before
        // collide (Player override; SELF/PLAYER movers).
        let delta = self.maybe_back_off_from_edge(world, delta, max_up_step);
        let movement = self.collide(world, delta, max_up_step);
        let movement_length = movement.length_sqr();
        if movement_length > 1.0e-7 || delta.length_sqr() - movement_length < 1.0e-7 {
            self.position = self.position.add(movement);
        }
        let x_collision = !mth::equal_f64(delta.x, movement.x);
        let z_collision = !mth::equal_f64(delta.z, movement.z);
        self.horizontal_collision = x_collision || z_collision;
        let moved_vertically = delta.y.abs() > 0.0;
        if moved_vertically {
            self.vertical_collision = delta.y != movement.y;
            self.vertical_collision_below = self.vertical_collision && delta.y < 0.0;
            self.on_ground = self.vertical_collision_below;
        }
        self.minor_horizontal_collision = false;
        // restituteMovementAfterCollisions (restitution 0):
        if moved_vertically && self.vertical_collision || self.horizontal_collision {
            let mut dm = self.delta_movement;
            if x_collision {
                dm.x = 0.0;
            }
            if z_collision {
                dm.z = 0.0;
            }
            if self.vertical_collision {
                dm.y = 0.0;
            }
            self.delta_movement = dm;
        }
        // updateFallDistanceAndCheckFallDamage subset: accumulate
        // downward movement; reset on ground (checkFallDamage).
        if movement.y < 0.0 && !self.in_water {
            // G9 water fallDistanceMultiplier 0 (wiped in
            // update_fluid_interaction); G10 lava
            // multiplier 0.5 scales the accumulation.
            let multiplier = if self.in_lava { 0.5 } else { 1.0 };
            self.fall_distance -= movement.y * multiplier;
        }
        if self.on_ground {
            if self.fall_distance > 0.0 {
                self.pending_fall_distance = self.fall_distance;
            }
            self.fall_distance = 0.0;
        }
    }

    /// G11 OG Player.maybeBackOffFromEdge: while staying
    /// on ground surface (shift, not flying), not moving
    /// up, and above ground within maxDownStep
    /// (= maxUpStep 0.6), shrink deltaX/deltaZ in 0.05
    /// steps (X alone, Z alone, then both) while the
    /// shrunk box could fall at least maxDownStep.
    /// Sneaking therefore stops at ledge edges.
    fn maybe_back_off_from_edge(
        &self,
        world: &dyn CollisionWorld,
        delta: Vec3,
        max_up_step: f32,
    ) -> Vec3 {
        let max_down_step = max_up_step;
        if delta.y > 0.0
            || !self.staying_on_ground_surface
            || !self.is_above_ground(world, max_down_step)
        {
            return delta;
        }
        let mut delta_x = delta.x;
        let mut delta_z = delta.z;
        let step_x = delta_x.signum() * 0.05;
        let step_z = delta_z.signum() * 0.05;
        while delta_x != 0.0 && self.can_fall_at_least(world, delta_x, 0.0, max_down_step as f64) {
            if delta_x.abs() <= 0.05 {
                delta_x = 0.0;
                break;
            }
            delta_x -= step_x;
        }
        while delta_z != 0.0 && self.can_fall_at_least(world, 0.0, delta_z, max_down_step as f64) {
            if delta_z.abs() <= 0.05 {
                delta_z = 0.0;
                break;
            }
            delta_z -= step_z;
        }
        while delta_x != 0.0
            && delta_z != 0.0
            && self.can_fall_at_least(world, delta_x, delta_z, max_down_step as f64)
        {
            if delta_x.abs() <= 0.05 {
                delta_x = 0.0;
            } else {
                delta_x -= step_x;
            }
            if delta_z.abs() <= 0.05 {
                delta_z = 0.0;
            } else {
                delta_z -= step_z;
            }
        }
        Vec3::new(delta_x, delta.y, delta_z)
    }

    /// OG Player.isAboveGround(maxDownStep).
    fn is_above_ground(&self, world: &dyn CollisionWorld, max_down_step: f32) -> bool {
        self.on_ground
            || self.fall_distance < max_down_step as f64
                && !self.can_fall_at_least(
                    world,
                    0.0,
                    0.0,
                    max_down_step as f64 - self.fall_distance,
                )
    }

    /// OG Player.canFallAtLeast: no collision for the
    /// box under the feet (deflated 1e-7) shifted by
    /// (deltaX, deltaZ), from minY-minHeight-1e-7 to minY.
    fn can_fall_at_least(
        &self,
        world: &dyn CollisionWorld,
        delta_x: f64,
        delta_z: f64,
        min_height: f64,
    ) -> bool {
        let bb = self.get_bounding_box();
        let probe = Aabb::new(
            bb.min_x + 1.0e-7 + delta_x,
            bb.min_y - min_height - 1.0e-7,
            bb.min_z + 1.0e-7 + delta_z,
            bb.max_x - 1.0e-7 + delta_x,
            bb.min_y,
            bb.max_z - 1.0e-7 + delta_z,
        );
        collect_colliders(world, probe).is_empty()
    }

    /// OG Entity.collide + step-up candidate logic.
    fn collide(&self, world: &dyn CollisionWorld, movement: Vec3, max_up_step: f32) -> Vec3 {
        let aabb = self.get_bounding_box();
        let movement_step = if movement.length_sqr() == 0.0 {
            movement
        } else {
            collide_bounding_box(world, movement, aabb)
        };
        let x_collision = movement.x != movement_step.x;
        let y_collision = movement.y != movement_step.y;
        let z_collision = movement.z != movement_step.z;
        let on_ground_after = y_collision && movement.y < 0.0;
        if max_up_step > 0.0 && (on_ground_after || self.on_ground) && (x_collision || z_collision)
        {
            let grounded = if on_ground_after {
                aabb.move_xyz(0.0, movement_step.y, 0.0)
            } else {
                aabb
            };
            let mut step_area = grounded.expand_towards(movement.x, max_up_step as f64, movement.z);
            if !on_ground_after {
                step_area = step_area.expand_towards(0.0, -1.0e-5, 0.0);
            }
            let colliders = collect_colliders(world, step_area);
            let candidates = collect_candidate_step_up_heights(
                grounded,
                &colliders,
                max_up_step,
                movement_step.y as f32,
            );
            for candidate in candidates {
                let step = collide_with_shapes(
                    Vec3::new(movement.x, candidate as f64, movement.z),
                    grounded,
                    &colliders,
                );
                if step.horizontal_distance_sqr() > movement_step.horizontal_distance_sqr() {
                    let distance_to_ground = aabb.min_y - grounded.min_y;
                    return step.subtract(Vec3::new(0.0, distance_to_ground, 0.0));
                }
            }
        }
        movement_step
    }

    pub fn is_in_water(&self) -> bool {
        self.in_water
    }
    pub fn is_under_water(&self) -> bool {
        self.eye_in_water
    }
    /// OG isInLava (fluidInteraction.isInFluid(LAVA)).
    pub fn is_in_lava(&self) -> bool {
        self.in_lava
    }
    pub fn is_eye_in_lava(&self) -> bool {
        self.eye_in_lava
    }
    /// OG isInLiquid: in water or lava.
    pub fn is_in_liquid(&self) -> bool {
        self.in_water || self.in_lava
    }
    /// OG igniteForTicks: raise remainingFireTicks to at
    /// least the given value (clearFreeze: no freeze
    /// state in starter scope).
    pub fn ignite_for_ticks(&mut self, ticks: i32) {
        if self.remaining_fire_ticks < ticks {
            self.remaining_fire_ticks = ticks;
        }
    }
    /// OG igniteForSeconds: floor(seconds * 20).
    pub fn ignite_for_seconds(&mut self, seconds: f32) {
        self.ignite_for_ticks((seconds * 20.0).floor() as i32);
    }
    /// OG lavaIgnite (player is not fireImmune):
    /// igniteForSeconds(15.0) = 300 ticks.
    pub fn lava_ignite(&mut self) {
        self.ignite_for_seconds(
            crate::net::minecraft::world::level::material::lava_fluid::IGNITE_SECONDS,
        );
    }
    /// OG clearFire: remainingFireTicks = min(0, current).
    pub fn clear_fire(&mut self) {
        self.remaining_fire_ticks = self.remaining_fire_ticks.min(0);
    }
    /// OG isOnFire (server form): remainingFireTicks > 0.
    pub fn is_on_fire(&self) -> bool {
        self.remaining_fire_ticks > 0
    }
    pub fn is_swimming(&self) -> bool {
        self.swimming
    }
    /// OG getFluidJumpThreshold: eyeHeight < 0.4 ? 0 : 0.4.
    pub fn get_fluid_jump_threshold(&self) -> f64 {
        if self.eye_height < 0.4 {
            0.0
        } else {
            0.4
        }
    }

    /// OG EntityFluidInteraction.update + applyCurrentsTo
    /// (water G9 + lava G10 trackers; splash sound/
    /// particles on entry are deferred — no audio/
    /// particle system, stated). Returns true when in
    /// any liquid this tick.
    pub fn update_fluid_interaction(&mut self, world: &dyn CollisionWorld) -> bool {
        self.was_in_water = self.in_water;
        self.was_in_lava = self.in_lava;
        self.in_water = false;
        self.eye_in_water = false;
        self.fluid_height = 0.0;
        self.in_lava = false;
        self.eye_in_lava = false;
        self.lava_height = 0.0;
        // getFluidInteractionBox: bounding box deflate 0.001.
        let bb = self.get_bounding_box();
        let (min_x, min_y, min_z) = (bb.min_x + 0.001, bb.min_y + 0.001, bb.min_z + 0.001);
        let (max_x, max_y, max_z) = (bb.max_x - 0.001, bb.max_y - 0.001, bb.max_z - 0.001);
        let x0 = min_x.floor() as i32;
        let y0 = min_y.floor() as i32;
        let z0 = min_z.floor() as i32;
        let x1 = max_x.ceil() as i32 - 1;
        let y1 = max_y.ceil() as i32 - 1;
        let z1 = max_z.ceil() as i32 - 1;
        let entity_y = bb.min_y;
        let eye_block_x = self.position.x.floor() as i32;
        let eye_y = self.get_eye_y();
        let eye_block_z = self.position.z.floor() as i32;
        // Per-fluid CurrentAccumulator (water, lava).
        let mut accumulated = [Vec3::ZERO, Vec3::ZERO];
        let mut current_count = [0i32, 0i32];
        let mut current_height = [0.0f64, 0.0f64];
        for x in x0..=x1 {
            for y in y0..=y1 {
                for z in z0..=z1 {
                    let fluid_state = world.fluid_state(x, y, z);
                    if fluid_state.is_empty() {
                        continue;
                    }
                    let index = match fluid_state.get_type() {
                        Fluid::Water => 0,
                        Fluid::Lava => 1,
                        Fluid::Empty => continue,
                    };
                    let above = world.fluid_state(x, y + 1, z);
                    let fluid_bottom = y as f64;
                    let fluid_top = fluid_bottom + fluid_state.get_height(above) as f64;
                    if fluid_top < min_y {
                        continue;
                    }
                    if x == eye_block_x && z == eye_block_z && eye_y >= fluid_bottom {
                        let sturdy_down = world.face_sturdy(x, y + 1, z, Direction::Down);
                        let top_for_camera = fluid_bottom
                            + fluid_state.get_height_for_camera(above, sturdy_down) as f64;
                        if eye_y <= top_for_camera {
                            if index == 0 {
                                self.eye_in_water = true;
                            } else {
                                self.eye_in_lava = true;
                            }
                        }
                    }
                    let height = fluid_top - entity_y;
                    if index == 0 {
                        self.fluid_height = self.fluid_height.max(height);
                    } else {
                        self.lava_height = self.lava_height.max(height);
                    }
                    // CurrentAccumulator.
                    let pos = BlockPos::new(x, y, z);
                    let mut flow = fluid_state.get_flow(
                        pos,
                        &|p| world.fluid_state(p.get_x(), p.get_y(), p.get_z()),
                        &|p| world.blocks_fluid_flow(p.get_x(), p.get_y(), p.get_z()),
                        &|p, d| world.face_sturdy(p.get_x(), p.get_y(), p.get_z(), d),
                    );
                    current_height[index] = current_height[index].max(height);
                    if current_height[index] < 0.4 {
                        flow = flow.scale(current_height[index]);
                    }
                    accumulated[index] = accumulated[index].add(flow);
                    current_count[index] += 1;
                }
            }
        }
        self.in_water = self.fluid_height > 0.0;
        self.in_lava = self.lava_height > 0.0;
        if self.in_water {
            // Water fallDistanceMultiplier 0: fall distance
            // is wiped while moving through water (OG
            // touchedWhileMoving -> multiplier 0). Lava's
            // 0.5 multiplier scales accumulation in move.
            self.fall_distance = 0.0;
            self.pending_fall_distance = 0.0;
        }
        // applyCurrentsTo per fluid (average flow *
        // flowScale: water 0.014, lava overworld
        // 0.0023333333333333335; min-impulse quirk exact).
        for (index, fluid) in [Fluid::Water, Fluid::Lava].into_iter().enumerate() {
            if current_count[index] != 0 && accumulated[index].length_sqr() >= 1.0e-5 {
                let mut impulse = accumulated[index]
                    .scale(1.0 / current_count[index] as f64)
                    .scale(fluid.get_flow_scale());
                let old = self.delta_movement;
                if (old.x + impulse.x).powi(2) + (old.z + impulse.z).powi(2) < 9.0e-6
                    && impulse.length() > 1.0e-5
                    && impulse.length() < 0.0045
                {
                    impulse = impulse.normalize().scale(0.0045);
                }
                self.add_delta_movement(impulse);
            }
        }
        self.in_water || self.in_lava
    }

    /// OG Entity.updateSwimming.
    pub fn update_swimming(&mut self, world: &dyn CollisionWorld, sprinting: bool) {
        if self.swimming {
            self.swimming = sprinting && self.in_water;
        } else {
            let block_pos = BlockPos::containing(self.position.x, self.position.y, self.position.z);
            let at_feet =
                world.fluid_state(block_pos.get_x(), block_pos.get_y(), block_pos.get_z());
            self.swimming = sprinting && self.eye_in_water && at_feet.is(Fluid::Water);
        }
        // G11 swimAmount approach (LivingEntity
        // .updateSwimAmount): isVisuallySwimming (pose
        // SWIMMING from last tick's pose update) drives
        // +-0.09/tick toward 1/0.
        self.swim_amount_o = self.swim_amount;
        if self.is_visually_swimming() {
            self.swim_amount = (self.swim_amount + 0.09).min(1.0);
        } else {
            self.swim_amount = (self.swim_amount - 0.09).max(0.0);
        }
    }

    /// OG moveRelative + getInputVector (Mth.sin/cos table).
    pub fn move_relative(&mut self, speed: f32, input: Vec3) {
        let delta = get_input_vector(input, speed, self.y_rot);
        self.add_delta_movement(delta);
    }
}

pub fn get_input_vector(input: Vec3, speed: f32, y_rot: f32) -> Vec3 {
    let length = input.length_sqr();
    if length < 1.0e-7 {
        return Vec3::ZERO;
    }
    let movement = (if length > 1.0 {
        input.normalize()
    } else {
        input
    })
    .scale(speed as f64);
    let sin = mth::sin((y_rot * (std::f32::consts::PI / 180.0)) as f64) as f64;
    let cos = mth::cos((y_rot * (std::f32::consts::PI / 180.0)) as f64) as f64;
    Vec3::new(
        movement.x * cos - movement.z * sin,
        movement.y,
        movement.z * cos + movement.x * sin,
    )
}

/// Full-cube colliders intersecting `area` (starter scope).
pub fn collect_colliders(world: &dyn CollisionWorld, area: Aabb) -> Vec<VoxelShape> {
    let mut out = Vec::new();
    let x0 = area.min_x.floor() as i32;
    let x1 = area.max_x.floor() as i32;
    let y0 = area.min_y.floor() as i32;
    let y1 = area.max_y.floor() as i32;
    let z0 = area.min_z.floor() as i32;
    let z1 = area.max_z.floor() as i32;
    for y in y0..=y1 {
        for z in z0..=z1 {
            for x in x0..=x1 {
                if world.is_solid(x, y, z) {
                    out.push(VoxelShape::create(Aabb::new(
                        x as f64,
                        y as f64,
                        z as f64,
                        x as f64 + 1.0,
                        y as f64 + 1.0,
                        z as f64 + 1.0,
                    )));
                }
            }
        }
    }
    out
}

pub fn collide_bounding_box(world: &dyn CollisionWorld, movement: Vec3, aabb: Aabb) -> Vec3 {
    let colliders = collect_colliders(world, aabb.expand_towards_vec(movement));
    collide_with_shapes(movement, aabb, &colliders)
}

/// OG collideWithShapes: axis order YZX if |x|<|z| else YXZ
/// (Direction.axisStepOrder).
pub fn collide_with_shapes(movement: Vec3, bounding_box: Aabb, shapes_list: &[VoxelShape]) -> Vec3 {
    if shapes_list.is_empty() {
        return movement;
    }
    let order: [usize; 3] = if movement.x.abs() < movement.z.abs() {
        [1, 2, 0]
    } else {
        [1, 0, 2]
    };
    let mut resolved = Vec3::ZERO;
    for axis in order {
        let axis_movement = movement.get_axis(axis);
        if axis_movement != 0.0 {
            let collision = shapes::collide(
                axis,
                bounding_box.move_vec(resolved),
                shapes_list,
                axis_movement,
            );
            resolved = resolved.with_axis(axis, collision);
        }
    }
    resolved
}

/// OG collectCandidateStepUpHeights for box colliders.
fn collect_candidate_step_up_heights(
    bounding_box: Aabb,
    colliders: &[VoxelShape],
    max_step_height: f32,
    step_height_to_skip: f32,
) -> Vec<f32> {
    let mut candidates: Vec<f32> = Vec::new();
    for collider in colliders {
        for b in &collider.boxes {
            for coord in [b.min_y, b.max_y] {
                let relative = (coord - bounding_box.min_y) as f32;
                if relative < 0.0 || relative == step_height_to_skip {
                    continue;
                }
                if relative > max_step_height {
                    continue;
                }
                if !candidates.contains(&relative) {
                    candidates.push(relative);
                }
            }
        }
    }
    candidates.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    candidates
}
