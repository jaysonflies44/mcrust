//! Port of `net/minecraft/client/multiplayer/MultiPlayerGameMode`
//! — C7, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-30 (tools/evidence_c7.py).
//!
//! Ported subset: destroy state machine
//! (DEFAULT_DESTROY_COOLDOWN_TICKS = 5, destroy stage
//! (int)(progress*10), no progress on the start tick, instant
//! break at initial progress >= 1, target/item change resets,
//! creative instabuild immediate break + delay 5), placement
//! via BlockItem.place order, pick reach 4.5 strict.
//! Adaptations (documented in KNOWN_DIFFERENCES.md): the local
//! world replaces the server round-trip (integrated-server
//! decision is C8); Minecraft.missTime (10) / rightClickDelay
//! (4) timing fields live here; falling-block scheduling/
//! entities live here (LevelTicks/entity list deferred);
//! deterministic starter loot only (leaves chance drops
//! deferred).
//! I3 drops (Jayson 0.16.1 defect 10): the direct-to-
//! inventory deviation is REMOVED. Survival break spawns
//! an ItemEntity via Block.popResource (pos block+0.5 +
//! nextDouble(-0.25,0.25) per axis, y - height/2, ctor
//! delta (rand*0.2-0.1, 0.2, rand*0.2-0.1), pickupDelay
//! 10) into `item_entities`; the platform drains them
//! into the world entity list (tick/merge/pickup there,
//! OG ItemEntity/Player.aiStep exactness from H).
//! Creative instabreak drops nothing (OG
//! preventsBlockDrops). Falling-block failed landing
//! drops via Entity.spawnAtLocation (pickupDelay 10).
//! I3 mining hit sound: OG client startDestroyBlock
//! fires addBreakingBlockEffects once, and the
//! integrated server (ServerPlayerGameMode.tick) sends
//! levelEvent 2020 (hit sound + particles) when
//! ticksSpentDestroying % 4 == 0, else 2019 (particles
//! only) -- so the hit sound repeats every 4 ticks
//! while mining, not once (the old once-only wiring
//! was Jayson's "breaking sound stops").
//! G7 swing wiring (Minecraft.startAttack/continueAttack/
//! startUseItem traced): break press on block/miss swings
//! main hand (miss sets missTime 10 + resetAttackStrength-
//! Ticker, no swing while missTime > 0), held break swings
//! whenever continueDestroyBlock returns true (including
//! destroyDelay ticks, OG quirk), successful placement
//! swings + itemUsed when count changed or instabuild.
//! Deferred: packets, prediction, attack entity, use item
//! beyond placement, spectator actions, tutorial.

use crate::net::minecraft::client::camera::Camera;
use crate::net::minecraft::client::particle::particle_engine::ParticleEvent;
use crate::net::minecraft::client::player::local_player::LocalPlayer;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::core::direction::Direction;
use crate::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::entity::ai::attributes::attributes as attr;
use crate::net::minecraft::world::entity::item::falling_block_entity::FallingBlockEntity;
use crate::net::minecraft::world::entity::item::item_entity::ItemEntity;
use crate::net::minecraft::world::entity::player::player;
use crate::net::minecraft::world::item::block_item;
use crate::net::minecraft::world::item::bucket_item;
use crate::net::minecraft::world::item::context::block_place_context::BlockPlaceContext;
use crate::net::minecraft::world::item::item_stack::ItemStack;
use crate::net::minecraft::world::item::items;
use crate::net::minecraft::world::level::block::blocks;
use crate::net::minecraft::world::level::block::falling_block::{is_free, FALL_SCHEDULE_DELAY};
use crate::net::minecraft::world::level::block::sounds::block_sound_set::BlockSoundSet;
use crate::net::minecraft::world::level::block::sounds::block_sound_sets;
use crate::net::minecraft::world::level::block::state::block_state::BlockState;
use crate::net::minecraft::world::level::block::state::properties::property::PropertyValue;
use crate::net::minecraft::world::level::block_getter::BlockGetter;
use crate::net::minecraft::world::level::clip_context::ClipContext;
use crate::net::minecraft::world::level::clip_context__block::ClipContextBlock;
use crate::net::minecraft::world::level::clip_context__fluid::ClipContextFluid;
use crate::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;
use crate::net::minecraft::world::level::levelgen::random_support;
use crate::net::minecraft::world::level::material::fluid::Fluid;
use crate::net::minecraft::world::phys::aabb::Aabb;
use crate::net::minecraft::world::phys::block_hit_result::BlockHitResult;
use crate::net::minecraft::world::phys::vec3::Vec3;
use crate::platform::sound::GameSoundEvent;

pub const DEFAULT_DESTROY_COOLDOWN_TICKS: i32 = 5;
/// Minecraft.missTime after a missed attack (survival-like).
pub const MISS_TIME_TICKS: i32 = 10;
/// Minecraft.rightClickDelay for held use repeat.
pub const RIGHT_CLICK_DELAY_TICKS: i32 = 4;
pub const MIN_Y: i32 = -64;
pub const MAX_Y: i32 = 319;

/// World surface the interaction logic needs. PlayableWorld
/// implements it with edit + relight + dirty-section tracking;
/// tests use an in-memory fixture.
pub trait InteractionWorld: BlockGetter {
    fn registries(&self) -> &BuiltInRegistries;
    /// Set a block; returns true when the state changed.
    fn set_block_state(&mut self, pos: BlockPos, state: BlockState) -> bool;
    /// Loaded-area + height bounds for edits/targeting.
    fn is_in_bounds(&self, pos: BlockPos) -> bool;
}

pub struct MultiPlayerGameMode {
    destroy_target: Option<BlockPos>,
    destroy_progress: f32,
    destroy_delay: i32,
    destroying_item_id: i32,
    miss_time: i32,
    right_click_delay: i32,
    prev_break_held: bool,
    prev_place_held: bool,
    scheduled_falling: Vec<(BlockPos, i32)>,
    pub falling_entities: Vec<FallingBlockEntity>,
    /// I3: block drops spawned this tick (OG
    /// Block.popResource addFreshEntity); the platform
    /// drains them into the world item-entity list.
    pub item_entities: Vec<ItemEntity>,
    /// Ticks spent destroying the current target
    /// (OG ServerPlayerGameMode ticksSpentDestroying;
    /// hit-sound levelEvent 2020 every 4th tick).
    destroy_ticks: i32,
    /// Level random for popResource offsets/deltas
    /// (OG level.getRandom()).
    random: LegacyRandomSource,
    edits: Vec<BlockPos>,
    /// G7: itemUsed(main hand) happened this tick; the
    /// game loop drains it into FirstPersonHandsAndItems.
    pub item_used_main: bool,
    /// G9: last crosshair eye/angles for BucketItem's own
    /// POV pick (SOURCE_ONLY for empty bucket).
    /// G12 queued sound events (drained by platform).
    pub sound_events: Vec<GameSoundEvent>,
    /// H queued particle events (drained by platform).
    pub particle_events: Vec<ParticleEvent>,
    pick_eye: Vec3,
    pick_yaw: f32,
    pick_pitch: f32,
}

impl Default for MultiPlayerGameMode {
    fn default() -> Self {
        Self::new()
    }
}

impl MultiPlayerGameMode {
    pub fn new() -> Self {
        Self {
            destroy_target: None,
            destroy_progress: 0.0,
            destroy_delay: 0,
            destroying_item_id: 0,
            miss_time: 0,
            right_click_delay: 0,
            prev_break_held: false,
            prev_place_held: false,
            scheduled_falling: Vec::new(),
            falling_entities: Vec::new(),
            item_entities: Vec::new(),
            destroy_ticks: 0,
            random: LegacyRandomSource::new(random_support::generate_unique_seed()),
            edits: Vec::new(),
            item_used_main: false,
            sound_events: Vec::new(),
            particle_events: Vec::new(),
            pick_eye: Vec3::ZERO,
            pick_yaw: 0.0,
            pick_pitch: 0.0,
        }
    }

    /// Crosshair pick: ClipContext OUTLINE / Fluid.NONE from the
    /// eye along the look vector, block reach 4.5 strict
    /// (closerThan). Outside loaded bounds reads as air, so
    /// border targets are the last loaded block.
    pub fn pick<W: InteractionWorld>(
        &self,
        world: &W,
        eye: Vec3,
        yaw_deg: f32,
        pitch_deg: f32,
    ) -> BlockHitResult {
        let camera = Camera::new(
            [eye.x as f32, eye.y as f32, eye.z as f32],
            yaw_deg,
            pitch_deg,
        );
        let f = camera.forward();
        let range = attr::BLOCK_INTERACTION_RANGE_DEFAULT;
        let to = eye.add(Vec3::new(f[0] as f64, f[1] as f64, f[2] as f64).scale(range));
        let context = ClipContext::new(eye, to, ClipContextBlock::Outline, ClipContextFluid::None);
        let hit = world.clip(&context);
        if hit.is_miss()
            || !player::can_interact_with_block(eye, hit.get_location(), range)
            || !world.is_in_bounds(hit.get_block_pos())
        {
            return BlockHitResult::miss(
                to,
                Direction::get_approximate_nearest_f64(eye.x - to.x, eye.y - to.y, eye.z - to.z),
                BlockPos::containing(to.x, to.y, to.z),
            );
        }
        hit
    }

    pub fn set_pick_context(&mut self, eye: Vec3, yaw_deg: f32, pitch_deg: f32) {
        self.pick_eye = eye;
        self.pick_yaw = yaw_deg;
        self.pick_pitch = pitch_deg;
    }

    /// Pick with a fluid context (BucketItem POV hit).
    pub fn pick_fluid<W: InteractionWorld>(
        &self,
        world: &W,
        eye: Vec3,
        yaw_deg: f32,
        pitch_deg: f32,
        fluid: ClipContextFluid,
    ) -> BlockHitResult {
        let camera = Camera::new(
            [eye.x as f32, eye.y as f32, eye.z as f32],
            yaw_deg,
            pitch_deg,
        );
        let f = camera.forward();
        let range = attr::BLOCK_INTERACTION_RANGE_DEFAULT;
        let to = eye.add(Vec3::new(f[0] as f64, f[1] as f64, f[2] as f64).scale(range));
        let context = ClipContext::new(eye, to, ClipContextBlock::Outline, fluid);
        let hit = world.clip(&context);
        if hit.is_miss()
            || !player::can_interact_with_block(eye, hit.get_location(), range)
            || !world.is_in_bounds(hit.get_block_pos())
        {
            return BlockHitResult::miss(
                to,
                Direction::get_approximate_nearest_f64(eye.x - to.x, eye.y - to.y, eye.z - to.z),
                BlockPos::containing(to.x, to.y, to.z),
            );
        }
        hit
    }

    pub fn destroy_target(&self) -> Option<BlockPos> {
        self.destroy_target
    }
    pub fn destroy_progress(&self) -> f32 {
        self.destroy_progress
    }
    /// OG destroy stage: progress > 0 ? (int)(progress*10) : -1.
    pub fn destroy_stage(&self) -> i32 {
        if self.destroy_target.is_some() && self.destroy_progress > 0.0 {
            (self.destroy_progress * 10.0) as i32
        } else {
            -1
        }
    }
    pub fn take_edits(&mut self) -> Vec<BlockPos> {
        std::mem::take(&mut self.edits)
    }

    pub fn take_sound_events(&mut self) -> Vec<GameSoundEvent> {
        std::mem::take(&mut self.sound_events)
    }

    pub fn take_particle_events(&mut self) -> Vec<ParticleEvent> {
        std::mem::take(&mut self.particle_events)
    }

    /// BlockState.getSounds(level): the block's sound
    /// set or EMPTY (noSound / unknown).
    fn sound_set<W: InteractionWorld>(world: &W, state: &BlockState) -> BlockSoundSet {
        let name = world
            .registries()
            .block
            .by_id_value(state.get_block_id())
            .and_then(|b| b.properties().block_sound_set.clone());
        block_sound_sets::by_name(name.as_ref().map(|id| id.get_path()))
    }

    fn stop_destroy(&mut self) {
        self.destroy_target = None;
        self.destroy_progress = 0.0;
        self.destroy_ticks = 0;
    }

    /// OG Block.popResource(level, pos, stack): spawn
    /// the drop as a world ItemEntity (never direct
    /// to inventory). Random order: three
    /// Mth.nextDouble(random, -0.25, 0.25) offsets
    /// (x, y, z), then the ItemEntity ctor draws
    /// (delta x rand, delta z rand, bobOffs rand).
    fn pop_resource(&mut self, pos: BlockPos, stack: ItemStack) {
        let offsets = (
            -0.25 + self.random.next_double() * 0.5,
            -0.25 + self.random.next_double() * 0.5,
            -0.25 + self.random.next_double() * 0.5,
        );
        let delta_rands = (
            self.random.next_double(),
            self.random.next_double(),
            self.random.next_float(),
        );
        self.item_entities.push(ItemEntity::pop_resource(
            (pos.get_x(), pos.get_y(), pos.get_z()),
            stack,
            offsets,
            delta_rands,
        ));
    }

    fn progress_per_tick<W: InteractionWorld>(
        &self,
        world: &W,
        player: &LocalPlayer,
        state: &BlockState,
    ) -> f32 {
        let Some(block) = world.registries().block.by_id_value(state.get_block_id()) else {
            return 0.0;
        };
        let correct = player::has_correct_tool_for_drops(
            block.properties().requires_correct_tool_for_drops,
            false, // starter items: no tool component
        );
        let speed = player::get_destroy_speed(
            1.0,
            attr::MINING_EFFICIENCY_DEFAULT,
            attr::BLOCK_BREAK_SPEED_DEFAULT,
            player.entity().eye_in_water,
            attr::SUBMERGED_MINING_SPEED_DEFAULT,
            player.entity().on_ground(),
        );
        block.get_destroy_progress(speed, correct)
    }

    fn break_block<W: InteractionWorld>(
        &mut self,
        world: &mut W,
        player: &mut LocalPlayer,
        pos: BlockPos,
    ) -> bool {
        let state = world.get_block_state(pos);
        if state.is_air() || !world.is_in_bounds(pos) {
            return false;
        }
        let air = world
            .registries()
            .block
            .by_id_value(blocks::AIR)
            .map(|b| b.default_block_state());
        let Some(air) = air else { return false };
        if !world.set_block_state(pos, air) {
            return false;
        }
        self.edits.push(pos);
        // H LevelEvent 2001 destroy particles (creative
        // instabreak included: OG playerWillDestroy fires
        // on every destroyBlock).
        self.particle_events.push(ParticleEvent::BlockBreak {
            pos,
            block_id: state.get_block_id(),
        });
        // G12 LevelEvent 2001 break sound.
        let set = Self::sound_set(world, &state);
        self.sound_events
            .push(GameSoundEvent::BlockBreak { set, pos });
        // G3 Block.playerDestroy exhaustion 0.005 (gated by
        // abilities.invulnerable inside cause_food_exhaustion).
        player.cause_food_exhaustion(player::EXHAUSTION_MINE);
        // Drops: OG Block.dropResources ->
        // popResource ItemEntity in the world.
        // Survival only (creative preventsBlockDrops),
        // correct-tool gate; inventory is NOT touched
        // until pickup after the 10-tick delay (I3).
        if !player.abilities.instabuild {
            let correct = world
                .registries()
                .block
                .by_id_value(state.get_block_id())
                .map(|b| {
                    player::has_correct_tool_for_drops(
                        b.properties().requires_correct_tool_for_drops,
                        false,
                    )
                })
                .unwrap_or(false);
            if let Some(item_id) = starter_drop(state.get_block_id(), correct) {
                self.pop_resource(pos, ItemStack::new(item_id, 1));
            }
        }
        self.schedule_falling_neighbours(world, pos);
        true
    }

    fn schedule_falling<W: InteractionWorld>(&mut self, world: &W, pos: BlockPos) {
        let state = world.get_block_state(pos);
        if matches!(state.get_block_id(), blocks::SAND | blocks::RED_SAND)
            && !self.scheduled_falling.iter().any(|(p, _)| *p == pos)
        {
            self.scheduled_falling.push((pos, FALL_SCHEDULE_DELAY));
        }
    }
    fn schedule_falling_neighbours<W: InteractionWorld>(&mut self, world: &W, pos: BlockPos) {
        for dir in Direction::VALUES {
            self.schedule_falling(world, pos.relative(dir));
        }
    }

    /// Attempt placement from the selected hotbar stack.
    /// Returns true when a block was placed.
    pub fn place<W: InteractionWorld>(
        &mut self,
        world: &mut W,
        player: &mut LocalPlayer,
        hit: &BlockHitResult,
    ) -> bool {
        if hit.is_miss() || !player.abilities.may_build {
            return false;
        }
        let selected = player.inventory.get_selected_item();
        if selected.is_empty() {
            return false;
        }
        if bucket_item::is_bucket(selected.get_item_id()) {
            return self.use_bucket(world, player, hit);
        }
        let Some(item) = world.registries().item.by_id_value(selected.get_item_id()) else {
            return false;
        };
        let Some(block_id) = block_item::get_block(item) else {
            return false;
        };
        let replaceable_at = |w: &W, pos: BlockPos| -> bool {
            let state = w.get_block_state(pos);
            w.registries()
                .block
                .by_id_value(state.get_block_id())
                .map(|b| b.can_be_replaced(Some(block_id)))
                .unwrap_or(false)
        };
        let context = BlockPlaceContext::new(
            *hit,
            selected.get_item_id(),
            replaceable_at(world, hit.get_block_pos()),
        );
        let pos = context.get_clicked_pos();
        if !world.is_in_bounds(pos) || !context.can_place(replaceable_at(world, pos)) {
            return false;
        }
        let state = {
            let registries = world.registries();
            block_item::get_placement_state(
                registries,
                block_id,
                context.get_clicked_face(),
                pos,
                &|p| world.get_block_state(p),
            )
        };
        let Some(state) = state else { return false };
        // Entity collision refusal: starter full cube vs player
        // (no self-exemption) and falling entities.
        let cube = Aabb::new(
            pos.get_x() as f64,
            pos.get_y() as f64,
            pos.get_z() as f64,
            pos.get_x() as f64 + 1.0,
            pos.get_y() as f64 + 1.0,
            pos.get_z() as f64 + 1.0,
        );
        if cube.intersects(player.entity().get_bounding_box())
            || self
                .falling_entities
                .iter()
                .any(|e| cube.intersects(e.get_bounding_box()))
        {
            return false;
        }
        if !world.set_block_state(pos, state.clone()) {
            return false;
        }
        self.edits.push(pos);
        // G12 BlockItem.place sound.
        let set = Self::sound_set(world, &state);
        self.sound_events
            .push(GameSoundEvent::BlockPlace { set, pos });
        player
            .inventory
            .consume_selected(1, player.abilities.instabuild);
        self.schedule_falling(world, pos);
        self.schedule_falling_neighbours(world, pos);
        true
    }

    /// G9 BucketItem.use (see bucket_item.rs). `hit` is the
    /// Fluid.NONE crosshair hit; empty bucket re-picks with
    /// SOURCE_ONLY from the stored pick context.
    pub fn use_bucket<W: InteractionWorld>(
        &mut self,
        world: &mut W,
        player: &mut LocalPlayer,
        hit: &BlockHitResult,
    ) -> bool {
        let selected = player.inventory.get_selected_item();
        let Some(content) = bucket_item::content(selected.get_item_id()) else {
            return false;
        };
        if content == Fluid::Empty {
            // Pickup: SOURCE_ONLY POV hit.
            let fluid_hit = self.pick_fluid(
                world,
                self.pick_eye,
                self.pick_yaw,
                self.pick_pitch,
                ClipContextFluid::SourceOnly,
            );
            let target = if fluid_hit.is_miss() { *hit } else { fluid_hit };
            if target.is_miss() {
                return false;
            }
            let pos = target.get_block_pos();
            let state = world.get_block_state(pos);
            let fluid_state = state.get_fluid_state();
            if !fluid_state.is_source() {
                return false;
            }
            // BucketPickup: liquid block (water/lava) ->
            // air; waterlogged leaves -> waterlogged=false.
            let new_state = if state.is_liquid() {
                match world
                    .registries()
                    .block
                    .by_id_value(blocks::AIR)
                    .map(|b| b.default_block_state())
                {
                    Some(air) => air,
                    None => return false,
                }
            } else if state.is_liquid_container() {
                let Some(block) = world.registries().block.by_id_value(state.get_block_id()) else {
                    return false;
                };
                block.set_value(&state, "waterlogged", PropertyValue::Boolean(false))
            } else {
                return false;
            };
            if !world.set_block_state(pos, new_state) {
                return false;
            }
            self.edits.push(pos);
            // G12 BucketPickup pickup sound.
            self.sound_events.push(GameSoundEvent::BucketFill {
                lava: fluid_state.get_type() == Fluid::Lava,
            });
            if !player.abilities.instabuild {
                // createFilledResult: consume one empty
                // bucket, give the fluid's bucket item
                // (water_bucket/lava_bucket; selected slot
                // when it empties, else inventory add).
                let filled_id = fluid_state.get_type().properties().bucket_item_id;
                let slot = player.inventory.get_selected_slot();
                let count = selected.get_count();
                if count <= 1 {
                    player
                        .inventory
                        .set_item(slot, ItemStack::new(filled_id, 1));
                } else {
                    player
                        .inventory
                        .set_item(slot, ItemStack::new(items::BUCKET, count - 1));
                    let mut filled = ItemStack::new(filled_id, 1);
                    let _ = player.inventory.add(&mut filled);
                }
            }
            return true;
        }
        // Filled bucket: place (Fluid.NONE hit). Only
        // water can enter a LiquidBlockContainer.
        if hit.is_miss() {
            return false;
        }
        let clicked_pos = hit.get_block_pos();
        let clicked_state = world.get_block_state(clicked_pos);
        let place_pos = if content == Fluid::Water
            && clicked_state.is_liquid_container()
            && !clicked_state
                .get_fluid_state()
                .is_source_of_type(Fluid::Water)
        {
            clicked_pos
        } else {
            clicked_pos.relative(hit.get_direction())
        };
        if !world.is_in_bounds(place_pos) {
            return false;
        }
        let target_state = world.get_block_state(place_pos);
        let may_replace = world
            .registries()
            .block
            .by_id_value(target_state.get_block_id())
            .map(|b| b.can_be_replaced(None))
            .unwrap_or(false);
        let container_place = content == Fluid::Water
            && target_state.is_liquid_container()
            && !target_state
                .get_fluid_state()
                .is_source_of_type(Fluid::Water);
        let place_liquid = may_replace || container_place;
        let sneaking = player.is_shift_key_down();
        let can_place_inside = target_state.is_air() || (place_liquid && !sneaking);
        if !can_place_inside {
            return false;
        }
        if container_place && place_pos == clicked_pos {
            // placeLiquid into waterlogged leaves.
            let Some(block) = world
                .registries()
                .block
                .by_id_value(target_state.get_block_id())
            else {
                return false;
            };
            let new_state =
                block.set_value(&target_state, "waterlogged", PropertyValue::Boolean(true));
            if !world.set_block_state(place_pos, new_state) {
                return false;
            }
        } else {
            if !may_replace && !target_state.is_air() {
                return false;
            }
            let liquid_block_id = match content {
                Fluid::Water => blocks::WATER,
                Fluid::Lava => blocks::LAVA,
                Fluid::Empty => return false,
            };
            let Some(liquid) = world
                .registries()
                .block
                .by_id_value(liquid_block_id)
                .map(|b| b.default_block_state())
            else {
                return false;
            };
            if !world.set_block_state(place_pos, liquid) {
                return false;
            }
        }
        self.edits.push(place_pos);
        // G12 BucketItem.playEmptySound.
        self.sound_events.push(GameSoundEvent::BucketEmpty {
            lava: content == Fluid::Lava,
            pos: place_pos,
        });
        if !player.abilities.instabuild {
            let slot = player.inventory.get_selected_slot();
            player
                .inventory
                .set_item(slot, ItemStack::new(items::BUCKET, 1));
        }
        true
    }

    fn tick_falling<W: InteractionWorld>(&mut self, world: &mut W, player: &mut LocalPlayer) {
        // Scheduled ticks (delay 2).
        let mut due = Vec::new();
        self.scheduled_falling.retain_mut(|(pos, left)| {
            *left -= 1;
            if *left <= 0 {
                due.push(*pos);
                false
            } else {
                true
            }
        });
        for pos in due {
            let state = world.get_block_state(pos);
            if !matches!(state.get_block_id(), blocks::SAND | blocks::RED_SAND)
                || pos.get_y() < MIN_Y
            {
                continue;
            }
            let below = world.get_block_state(pos.below());
            let below_replaceable = world
                .registries()
                .block
                .by_id_value(below.get_block_id())
                .map(|b| b.properties().replaceable)
                .unwrap_or(false);
            if is_free(&below, below_replaceable) {
                let air = world
                    .registries()
                    .block
                    .by_id_value(blocks::AIR)
                    .map(|b| b.default_block_state());
                if let Some(air) = air {
                    if world.set_block_state(pos, air) {
                        self.edits.push(pos);
                        self.falling_entities
                            .push(FallingBlockEntity::new(pos, state));
                        // OG neighbour update: column above
                        // undermined, schedule its fall.
                        self.schedule_falling_neighbours(world, pos);
                    }
                }
            }
        }
        // Falling entities.
        let mut landed = Vec::new();
        for (i, entity) in self.falling_entities.iter_mut().enumerate() {
            let free_at = |p: BlockPos| {
                let s = world.get_block_state(p);
                let rep = world
                    .registries()
                    .block
                    .by_id_value(s.get_block_id())
                    .map(|b| b.properties().replaceable)
                    .unwrap_or(false);
                is_free(&s, rep) && world.is_in_bounds(p)
            };
            if let Some(place_pos) = entity.tick_fall(&free_at) {
                landed.push((i, Some(place_pos)));
            } else if entity.timed_out(MIN_Y) {
                landed.push((i, None));
            }
        }
        for (i, place_pos) in landed.into_iter().rev() {
            let entity = self.falling_entities.remove(i);
            let mut placed = false;
            if let Some(pos) = place_pos {
                let existing = world.get_block_state(pos);
                let replaceable = world
                    .registries()
                    .block
                    .by_id_value(existing.get_block_id())
                    .map(|b| b.can_be_replaced(Some(entity.block_state.get_block_id())))
                    .unwrap_or(false);
                if world.is_in_bounds(pos) && replaceable {
                    placed = world.set_block_state(pos, entity.block_state.clone());
                    if placed {
                        self.edits.push(pos);
                        self.schedule_falling(world, pos);
                    }
                }
            }
            if !placed && !player.abilities.instabuild {
                // OG FallingBlockEntity: spawnAtLocation
                // (entity pos, ctor delta, pickupDelay
                // 10) -- a world ItemEntity, not direct
                // to inventory (I3).
                if let Some(item_id) = starter_drop(entity.block_state.get_block_id(), true) {
                    let delta_rands = (
                        self.random.next_double(),
                        self.random.next_double(),
                        self.random.next_float(),
                    );
                    self.item_entities.push(ItemEntity::spawn_at_location(
                        entity.position,
                        ItemStack::new(item_id, 1),
                        delta_rands,
                    ));
                }
            }
        }
    }

    /// One interaction tick. `hit` is this tick's pick result.
    pub fn tick_interaction<W: InteractionWorld>(
        &mut self,
        world: &mut W,
        player: &mut LocalPlayer,
        hit: &BlockHitResult,
        break_held: bool,
        place_held: bool,
    ) {
        if self.miss_time > 0 {
            self.miss_time -= 1;
        }
        if self.right_click_delay > 0 {
            self.right_click_delay -= 1;
        }
        let break_pressed = break_held && !self.prev_break_held;
        let place_pressed = place_held && !self.prev_place_held;
        self.prev_break_held = break_held;
        self.prev_place_held = place_held;

        // Breaking (G7 swing: see module docs).
        if !break_held {
            self.miss_time = 0;
        }
        if !break_held || !player.abilities.may_build {
            self.stop_destroy();
        } else if break_pressed && self.miss_time > 0 {
            // OG startAttack returns false while missTime > 0.
            self.stop_destroy();
        } else if hit.is_miss() {
            self.stop_destroy();
            if break_pressed {
                self.miss_time = MISS_TIME_TICKS;
                player.living.reset_attack_strength_ticker();
                player.living.swing(false);
            }
        } else {
            if break_pressed {
                player.living.swing(false);
            } else if self.miss_time == 0 {
                // continueDestroyBlock returns true on every
                // held tick in the starter paths (delay,
                // instabuild, progress, start), so OG swings
                // each held tick; SwingState gates restarts.
                player.living.swing(false);
            }
            let pos = hit.get_block_pos();
            let item_id = player.inventory.get_selected_item().get_item_id();
            if !break_pressed && self.destroy_delay > 0 {
                // OG continueDestroyBlock: destroyDelay
                // decrements and returns (held creative
                // break repeats every 6 ticks: break,
                // 5 delay ticks, break).
                self.destroy_delay -= 1;
            } else if player.abilities.instabuild {
                // OG start/continueDestroyBlock instabuild:
                // immediate break, destroyDelay = 5. No
                // drops (preventsBlockDrops in break_block).
                if self.break_block(world, player, pos) {
                    self.destroy_delay = DEFAULT_DESTROY_COOLDOWN_TICKS;
                }
            } else if self.destroy_target != Some(pos) || self.destroying_item_id != item_id {
                // Start: no progress added on the start tick,
                // unless instant-break (progress >= 1).
                // OG startDestroyBlock: instant break skips
                // addBreakingBlockEffects entirely; otherwise
                // it fires once here, and the integrated
                // server re-fires hit sound every 4 ticks
                // spent destroying (I3, see continue branch).
                let state = world.get_block_state(pos);
                if self.progress_per_tick(world, player, &state) >= 1.0 {
                    if self.break_block(world, player, pos) {
                        self.destroy_delay = DEFAULT_DESTROY_COOLDOWN_TICKS;
                    }
                    self.stop_destroy();
                } else {
                    let set = Self::sound_set(world, &state);
                    self.sound_events
                        .push(GameSoundEvent::BlockHit { set, pos });
                    self.particle_events.push(ParticleEvent::BreakingHit {
                        pos,
                        direction: hit.get_direction(),
                        block_id: state.get_block_id(),
                    });
                    self.destroy_target = Some(pos);
                    self.destroying_item_id = item_id;
                    self.destroy_progress = 0.0;
                    self.destroy_ticks = 0;
                }
            } else {
                let state = world.get_block_state(pos);
                self.destroy_progress += self.progress_per_tick(world, player, &state);
                self.destroy_ticks += 1;
                if self.destroy_progress >= 1.0 {
                    if self.break_block(world, player, pos) {
                        self.destroy_delay = DEFAULT_DESTROY_COOLDOWN_TICKS;
                    }
                    self.stop_destroy();
                } else {
                    // OG ServerPlayerGameMode.tick:
                    // levelEvent 2020 (hit sound +
                    // particles) when ticksSpentDestroying
                    // % 4 == 0, else 2019 (particles
                    // only). Client start already fired
                    // once on the start tick.
                    if self.destroy_ticks % 4 == 0 {
                        let set = Self::sound_set(world, &state);
                        self.sound_events
                            .push(GameSoundEvent::BlockHit { set, pos });
                    }
                    self.particle_events.push(ParticleEvent::BreakingHit {
                        pos,
                        direction: hit.get_direction(),
                        block_id: state.get_block_id(),
                    });
                }
            }
        }

        // Placement: press, then held repeat every
        // rightClickDelay (4) ticks. G7: success swings;
        // itemUsed when the count changed or instabuild.
        if place_held && (place_pressed || self.right_click_delay == 0) {
            let old_count = player.inventory.get_selected_item().get_count();
            let placed = self.place(world, player, hit);
            if placed {
                player.living.swing(false);
                let new_count = player.inventory.get_selected_item().get_count();
                if new_count != old_count || player.abilities.instabuild {
                    self.item_used_main = true;
                }
            }
            if placed || place_pressed {
                self.right_click_delay = RIGHT_CLICK_DELAY_TICKS;
            }
        }

        self.tick_falling(world, player);
    }
}

/// Deterministic starter loot by hand (JAR loot tables,
/// evidence_c7.py). Leaves chance drops deferred; glass needs
/// silk touch; stone/cobblestone gated by correct tool.
pub fn starter_drop(block_id: i32, correct_tool: bool) -> Option<i32> {
    match block_id {
        blocks::GRASS_BLOCK => Some(items::DIRT),
        blocks::DIRT => Some(items::DIRT),
        blocks::STONE => {
            if correct_tool {
                Some(items::COBBLESTONE)
            } else {
                None
            }
        }
        blocks::COBBLESTONE => {
            if correct_tool {
                Some(items::COBBLESTONE)
            } else {
                None
            }
        }
        // Obsidian loot: itself, gated by correct tool
        // (needs_diamond_tool; no diamond pickaxe in the
        // starter items, so by hand it drops nothing).
        blocks::OBSIDIAN => {
            if correct_tool {
                Some(items::OBSIDIAN)
            } else {
                None
            }
        }
        blocks::OAK_PLANKS => Some(items::OAK_PLANKS),
        blocks::OAK_LOG => Some(items::OAK_LOG),
        blocks::SAND => Some(items::SAND),
        // H loot (JAR loot_table/blocks/*.json): red_sand,
        // terracotta + 16 dyed, red_sandstone drop self
        // (survives_explosion), gated by correct tool where
        // OG requiresCorrectToolForDrops (terracotta family
        // + red_sandstone; mineable/pickaxe). snow_block:
        // silk-touch self, else 4 snowballs (no snowball
        // item defined: by-hand drop deferred, stated).
        // ice/packed_ice/blue_ice: silk-touch only, so no
        // by-hand drop (exact for this loot slice).
        blocks::RED_SAND => Some(items::RED_SAND),
        blocks::TERRACOTTA
        | blocks::WHITE_TERRACOTTA
        | blocks::ORANGE_TERRACOTTA
        | blocks::MAGENTA_TERRACOTTA
        | blocks::LIGHT_BLUE_TERRACOTTA
        | blocks::YELLOW_TERRACOTTA
        | blocks::LIME_TERRACOTTA
        | blocks::PINK_TERRACOTTA
        | blocks::GRAY_TERRACOTTA
        | blocks::LIGHT_GRAY_TERRACOTTA
        | blocks::CYAN_TERRACOTTA
        | blocks::PURPLE_TERRACOTTA
        | blocks::BLUE_TERRACOTTA
        | blocks::BROWN_TERRACOTTA
        | blocks::GREEN_TERRACOTTA
        | blocks::RED_TERRACOTTA
        | blocks::BLACK_TERRACOTTA => {
            if correct_tool {
                // Block id -> item id is not identity for
                // the dyed range; resolve via the table.
                Some(terracotta_item(block_id))
            } else {
                None
            }
        }
        blocks::RED_SANDSTONE => {
            if correct_tool {
                Some(items::RED_SANDSTONE)
            } else {
                None
            }
        }
        // J dappled loot (JAR loot_table/blocks/*.json):
        // coarse_dirt/logs/sapling/red_shrub/brown_mushroom
        // drop self (survives_explosion); leaf_litter drops
        // itself with count = segment_amount (count >1
        // deferred in this single-item slice, stated);
        // leaves drop sapling/stick by chance and short_grass
        // seeds by chance (chance drops deferred, as oak
        // leaves) so by-hand deterministic drop is None.
        blocks::COARSE_DIRT => Some(items::COARSE_DIRT),
        blocks::POPLAR_SAPLING => Some(items::POPLAR_SAPLING),
        blocks::SPRUCE_LOG => Some(items::SPRUCE_LOG),
        blocks::POPLAR_LOG => Some(items::POPLAR_LOG),
        blocks::RED_SHRUB => Some(items::RED_SHRUB),
        blocks::BROWN_MUSHROOM => Some(items::BROWN_MUSHROOM),
        blocks::LEAF_LITTER => Some(items::LEAF_LITTER),
        _ => None,
    }
}

/// H: terracotta block id -> its BlockItem id (registry
/// orders differ: dyed blocks 541..=556, items 578..=593;
/// plain terracotta block 612, item 613).
fn terracotta_item(block_id: i32) -> i32 {
    match block_id {
        blocks::TERRACOTTA => items::TERRACOTTA,
        id => items::WHITE_TERRACOTTA + (id - blocks::WHITE_TERRACOTTA),
    }
}
