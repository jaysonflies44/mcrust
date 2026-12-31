//! Partial port of `net/minecraft/client/player/LocalPlayer`
//! — C6, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-30. Subset: applyInput
//! (modifyInput: scale 0.98F, sneaking factor from
//! SNEAKING_SPEED 0.3, square-movement correction), sprint
//! start/stop subset (sprint key + forward impulse; double-tap
//! sprintTriggerTime with Options sprintWindow default traced
//! in evidence script), crouching flag from shift, aiStep
//! order (input.tick -> sprint logic -> super.aiStep), tick
//! with position_o snapshot for partial-tick interpolation.
//! Network, flight, portals, tutorial, vehicles deferred.
//! G11: ClientAvatarState (walkDist/bob/cloak),
//! AbstractClientPlayer.updateBob, Player pose update
//! (standing/crouching/swimming dimensions + eye with
//! fit checks), sneak edge back-off flag, deathTime
//! reset on respawn. xBob/yBob are the hand view-lag
//! values (not walk bob — that is ClientAvatarState).

use super::abstract_client_player;
use super::client_input::ClientInput;
use crate::net::minecraft::client::entity::client_avatar_state::ClientAvatarState;
use crate::net::minecraft::client::particle::particle_engine::ParticleEvent;
use crate::net::minecraft::sounds::sound_events;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::difficulty::Difficulty;
use crate::net::minecraft::world::entity::ai::attributes::attributes as attr;
use crate::net::minecraft::world::entity::avatar;
use crate::net::minecraft::world::entity::entity::{CollisionWorld, Entity};
use crate::net::minecraft::world::entity::experience_orb::ExperienceOrb;
use crate::net::minecraft::world::entity::item::item_entity::ItemEntity;
use crate::net::minecraft::world::entity::living_entity::HurtOutcome;
use crate::net::minecraft::world::entity::living_entity::HurtSource;
use crate::net::minecraft::world::entity::living_entity::LivingEntity;
use crate::net::minecraft::world::entity::player::abilities::Abilities;
use crate::net::minecraft::world::entity::player::inventory::Inventory;
use crate::net::minecraft::world::entity::player::player;
use crate::net::minecraft::world::entity::pose::Pose;
use crate::net::minecraft::world::food::food_data::FoodData;
use crate::net::minecraft::world::item::item_stack::ItemStack;
use crate::net::minecraft::world::item::items;
use crate::net::minecraft::world::level::game_type::GameType;
use crate::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;
use crate::net::minecraft::world::level::levelgen::random_support;
use crate::net::minecraft::world::phys::vec2::Vec2;
use crate::net::minecraft::world::phys::vec3::Vec3;
use crate::platform::sound::GameSoundEvent;

pub struct LocalPlayer {
    pub living: LivingEntity,
    pub input: ClientInput,
    pub crouching: bool,
    pub sprint_trigger_time: i32,
    pub x_bob: f32,
    pub y_bob: f32,
    pub x_bob_o: f32,
    pub y_bob_o: f32,
    /// C7: OG Player.inventory / abilities (composition here).
    pub inventory: Inventory,
    pub abilities: Abilities,
    pub game_type: GameType,
    /// G3 OG Player.foodData.
    pub food_data: FoodData,
    /// G3 OG Player experience fields + score.
    pub experience_level: i32,
    pub total_experience: i32,
    pub experience_progress: f32,
    pub enchantment_seed: i32,
    pub score: i32,
    /// G3: death-message lang key of the killing blow
    /// (CombatTracker subset), None while alive.
    pub death_message_key: Option<&'static str>,
    /// G5 OG Player.jumpTriggerTime (double-jump fly
    /// toggle window, 7 ticks).
    pub jump_trigger_time: i32,
    /// G5 previous tick jump key (OG wasJumping).
    pub prev_jump: bool,
    /// G5: playerGameType came from the player save
    /// (platform keeps it instead of level GameType).
    pub has_saved_game_type: bool,
    /// G9 OG LocalPlayer.waterVisionTime 0..600.
    pub water_vision_time: i32,
    /// G11 OG AbstractClientPlayer.clientAvatarState.
    pub avatar_state: ClientAvatarState,
    /// G12 queued sound events (drained by platform).
    pub sound_events: Vec<GameSoundEvent>,
    /// H queued particle events (drained by platform).
    pub particle_events: Vec<ParticleEvent>,
    /// G12 OG Player.lastLevelUpTime (tickCount).
    pub last_level_up_time: i32,
    /// G12 OG Entity.extinguishSoundCooldown.
    pub extinguish_sound_cooldown: i32,
    /// H OG Player.takeXpDelay (orb pickup gate,
    /// decremented in Player.tick).
    pub take_xp_delay: i32,
    /// H GameRules.KEEP_INVENTORY (default false; no
    /// game-rule system yet, platform may set it).
    pub keep_inventory: bool,
    /// H death item drops awaiting platform drain into
    /// the world item-entity list (OG addFreshEntity).
    pub pending_death_drops: Vec<ItemEntity>,
    /// H death XP orbs awaiting platform drain.
    /// Rendering/entity-list wiring deferred (renderer
    /// stream concurrent); orb logic is ported and
    /// tested, orbs are NOT ticked while pending.
    pub pending_experience_orbs: Vec<ExperienceOrb>,
    /// H OG Entity.random (death scatter / orb delta /
    /// poof spawn draws).
    pub random: LegacyRandomSource,
}

impl LocalPlayer {
    pub fn new(position: Vec3) -> Self {
        Self {
            living: LivingEntity::new(player::create_entity(position), player::MOVEMENT_SPEED),
            input: ClientInput::new(),
            crouching: false,
            sprint_trigger_time: 0,
            x_bob: 0.0,
            y_bob: 0.0,
            x_bob_o: 0.0,
            y_bob_o: 0.0,
            inventory: Inventory::new(),
            abilities: {
                let mut a = Abilities::new();
                GameType::Survival.update_player_abilities(&mut a);
                a
            },
            game_type: GameType::Survival,
            food_data: FoodData::new(),
            experience_level: player::DEFAULT_EXPERIENCE_LEVEL,
            total_experience: player::DEFAULT_TOTAL_EXPERIENCE,
            experience_progress: 0.0,
            enchantment_seed: 0,
            score: player::DEFAULT_SCORE,
            death_message_key: None,
            jump_trigger_time: 0,
            prev_jump: false,
            has_saved_game_type: false,
            water_vision_time: 0,
            avatar_state: ClientAvatarState::new(),
            sound_events: Vec::new(),
            particle_events: Vec::new(),
            last_level_up_time: 0,
            extinguish_sound_cooldown: 0,
            take_xp_delay: 0,
            keep_inventory: false,
            pending_death_drops: Vec::new(),
            pending_experience_orbs: Vec::new(),
            random: LegacyRandomSource::new(random_support::generate_unique_seed()),
        }
    }

    /// H drain death item drops (platform addFreshEntity
    /// equivalent).
    pub fn take_pending_death_drops(&mut self) -> Vec<ItemEntity> {
        std::mem::take(&mut self.pending_death_drops)
    }

    /// H drain death XP orbs.
    pub fn take_pending_experience_orbs(&mut self) -> Vec<ExperienceOrb> {
        std::mem::take(&mut self.pending_experience_orbs)
    }
    pub fn take_sound_events(&mut self) -> Vec<GameSoundEvent> {
        std::mem::take(&mut self.sound_events)
    }

    pub fn take_particle_events(&mut self) -> Vec<ParticleEvent> {
        std::mem::take(&mut self.particle_events)
    }
    /// G5 gamemode switch (World Options personal /
    /// create / load): GameType.updatePlayerAbilities
    /// applied live. Creative keeps current flying;
    /// survival/adventure clear it (OG exact).
    pub fn set_game_type(&mut self, game_type: GameType) {
        self.game_type = game_type;
        game_type.update_player_abilities(&mut self.abilities);
    }
    pub fn is_creative(&self) -> bool {
        self.game_type.is_creative()
    }
    pub fn has_infinite_materials(&self) -> bool {
        player::has_infinite_materials(&self.abilities)
    }
    pub fn entity(&self) -> &Entity {
        &self.living.entity
    }
    pub fn is_shift_key_down(&self) -> bool {
        self.input.key_presses.shift
    }
    pub fn is_moving_slowly(&self) -> bool {
        self.crouching
    }
    /// OG applyInput (controlled camera path).
    pub fn apply_input(&mut self) {
        let modified = self.modify_input(self.input.get_move_vector());
        self.living.xxa = modified.x;
        self.living.zza = modified.y;
        self.living.jumping = self.input.key_presses.jump;
        self.y_bob_o = self.y_bob;
        self.x_bob_o = self.x_bob;
        self.x_bob += (self.living.entity.x_rot - self.x_bob) * 0.5;
        self.y_bob += (self.living.entity.y_rot - self.y_bob) * 0.5;
    }
    fn modify_input(&self, input: Vec2) -> Vec2 {
        if input.length_squared() == 0.0 {
            return input;
        }
        let mut new_input = input.scale(0.98);
        if self.is_moving_slowly() {
            new_input = new_input.scale(attr::SNEAKING_SPEED_DEFAULT as f32);
        }
        modify_input_speed_for_square_movement(new_input)
    }
    /// One 20 TPS tick at Normal difficulty (host tests).
    pub fn tick(&mut self, world: &dyn CollisionWorld) {
        self.tick_with_difficulty(world, Difficulty::Normal);
    }

    /// One 20 TPS tick. Caller sets `self.input` from keyboard
    /// or touch before calling (OG input.tick inside aiStep).
    /// G3 survival order (in-process ServerPlayer subset):
    /// movement (fall capture, jump/sprint exhaustion) ->
    /// fall damage -> peaceful tickRegeneration -> FoodData
    /// tick -> hurt/cooldown timers. OG interleaves these
    /// across ServerPlayer.doTick/tick + Player.aiStep; the
    /// observable per-tick amounts are the OG ones.
    pub fn tick_with_difficulty(&mut self, world: &dyn CollisionWorld, difficulty: Difficulty) {
        let start = self.living.entity.position;
        // G11 AbstractClientPlayer.tick: avatarState.tick
        // (walkDistO snapshot, cloak) before super.tick.
        self.avatar_state
            .tick(start, self.living.entity.delta_movement);
        {
            let e = &mut self.living.entity;
            e.position_o = e.position;
            e.y_rot_o = e.y_rot;
            e.x_rot_o = e.x_rot;
            e.tick_count += 1;
            if e.invulnerable_time > 0 {
                e.invulnerable_time -= 1;
            }
        }
        self.living.just_jumped = false;
        // G9 Entity.baseTick order: fluid interaction
        // (currents applied) then updateSwimming, before
        // aiStep travel.
        self.living.entity.update_fluid_interaction(world);
        self.living
            .entity
            .update_swimming(world, self.living.is_sprinting());
        // H Entity.baseTick sprint particle:
        // canSpawnSprintParticle = sprinting && !inLiquid
        // && !spectator && !crouching && alive (one per
        // tick; walking spawns nothing in OG).
        {
            let e = &self.living.entity;
            if self.living.is_sprinting()
                && !e.in_water
                && !e.in_lava
                && self.game_type != GameType::Spectator
                && !self.crouching
                && !self.living.is_dead_or_dying()
            {
                self.particle_events.push(ParticleEvent::Sprint {
                    position: e.position,
                    delta_movement: e.delta_movement,
                    width: e.width,
                });
            }
        }
        // G10 Entity.baseTick fire/lava (after fluid
        // interaction + swimming, before aiStep travel).
        self.tick_fire();
        self.ai_step(world);
        self.tick_air_supply();
        // G7: walk/body/head/swing animation state.
        self.living.tick_animation(start);
        // G11 LocalPlayer.move: addWalkedDistance
        // (horizontal moved * 0.6F) — bob phase source.
        {
            let end = self.living.entity.position;
            let dx = (end.x - start.x) as f32;
            let dz = (end.z - start.z) as f32;
            self.avatar_state
                .add_walk_distance((dx * dx + dz * dz).sqrt() * 0.6);
        }
        // G11 Player.tick tail: updatePlayerPose (dims +
        // eye for next tick movement / camera smoothing).
        self.update_player_pose(world);
        if self.living.just_jumped {
            // ServerPlayer.jumpFromGround exhaustion.
            self.cause_food_exhaustion(
                crate::net::minecraft::server::level::server_player::jump_exhaustion(
                    self.living.is_sprinting(),
                ),
            );
        }
        let end = self.living.entity.position;
        self.check_movement_statistics(end.x - start.x, end.y - start.y, end.z - start.z);
        // checkFallDamage -> Block.fallOn (starter reduction
        // 0) -> Player.causeFallDamage (mayfly gate).
        let fall = self.living.entity.pending_fall_distance;
        self.living.entity.pending_fall_distance = 0.0;
        if fall > 0.0 {
            // H LivingEntity.checkFallDamage landing
            // particles (power/count in particle_engine;
            // creative flight landing counts too in OG —
            // the server check has no gamemode gate).
            self.particle_events.push(ParticleEvent::Landing {
                position: self.living.entity.position,
                fall_distance: fall,
            });
            self.cause_fall_damage(fall, 1.0);
        }
        if !self.living.is_dead_or_dying() {
            self.tick_regeneration(difficulty);
            let outcome = self.food_data.tick(
                difficulty,
                true, // NATURAL_HEALTH_REGENERATION default
                self.living.can_heal_naturally(),
                self.living.get_health(),
            );
            if outcome.heal > 0.0 {
                self.living.heal_naturally(outcome.heal);
            }
            if outcome.starve_damage > 0.0 {
                self.hurt(outcome.starve_damage, player::DEATH_MESSAGE_STARVE);
            }
        }
        // H Player.tick takeXpDelay--.
        if self.take_xp_delay > 0 {
            self.take_xp_delay -= 1;
        }
        self.living.tick_hurt_timers();
        self.tick_death();
    }

    /// OG ServerPlayer.tickRegeneration (Peaceful only):
    /// every 20 ticks heal 1 + saturation +1 (cap check
    /// < 20, OG can overshoot to <21), every 10 ticks
    /// food +1 while needsFood. NATURAL_HEALTH_REGENERATION
    /// default true.
    fn tick_regeneration(&mut self, difficulty: Difficulty) {
        if difficulty != Difficulty::Peaceful {
            return;
        }
        let tick_count = self.living.entity.tick_count;
        if tick_count % 20 == 0 {
            if self.living.get_health() < self.living.get_max_health() {
                self.living.heal(1.0);
            }
            let saturation = self.food_data.get_saturation_level();
            if saturation < 20.0 {
                self.food_data.set_saturation(saturation + 1.0);
            }
        }
        if tick_count % 10 == 0 && self.food_data.needs_food() {
            self.food_data
                .set_food_level(self.food_data.get_food_level() + 1);
        }
    }

    /// OG ServerPlayer.checkMovementStatistics subset:
    /// on-ground sprinting 0.1 * cm * 0.01; swimming or
    /// eye-in-water 0.01 * cm3d * 0.01; in-water 0.01 *
    /// cmHorizontal * 0.01 (G9). Walk/crouch 0.0.
    fn check_movement_statistics(&mut self, dx: f64, dy: f64, dz: f64) {
        if dx == 0.0 && dy == 0.0 && dz == 0.0 {
            return;
        }
        let e = &self.living.entity;
        if e.swimming || e.eye_in_water {
            let cm = (dx * dx + dy * dy + dz * dz).sqrt() * 100.0;
            self.cause_food_exhaustion((0.01 * cm * 0.01) as f32);
            return;
        }
        if e.in_water {
            let cm = (dx * dx + dz * dz).sqrt() * 100.0;
            self.cause_food_exhaustion((0.01 * cm * 0.01) as f32);
            return;
        }
        if dx == 0.0 && dz == 0.0 {
            return;
        }
        if self.living.entity.on_ground() && self.living.is_sprinting() {
            let amount =
                crate::net::minecraft::server::level::server_player::sprint_movement_exhaustion(
                    dx, dz,
                );
            if amount > 0.0 {
                self.cause_food_exhaustion(amount);
            }
        }
    }

    /// OG Player.causeFoodExhaustion: no-op while
    /// abilities.invulnerable (creative abilities are G5;
    /// interim creative still charges, stated).
    pub fn cause_food_exhaustion(&mut self, amount: f32) {
        if !self.abilities.invulnerable {
            self.food_data.add_exhaustion(amount);
        }
    }

    /// OG Player.hurtServer gate subset + LivingEntity
    /// hurt: invulnerable ability blocks (fall/starve do
    /// not bypass invulnerability; their damage-type
    /// exhaustion is 0.0 and scaling is
    /// when_caused_by_living_non_player, so no difficulty
    /// scaling and no hurt exhaustion for G3 sources).
    /// H: damage-type tag outcomes by source — lava is
    /// the only starter source armor reduces; fall /
    /// drown / starve / on_fire / generic bypass armor;
    /// all are no_knockback (JAR tag data).
    pub fn hurt(&mut self, damage: f32, death_message_key: &'static str) -> HurtOutcome {
        let bypasses_armor = death_message_key != player::DEATH_MESSAGE_LAVA;
        self.hurt_with_source(
            damage,
            death_message_key,
            HurtSource::environmental(bypasses_armor),
        )
    }

    /// H attacker hit (mob/player melee subset): armor
    /// applies, knockback 0.4 away from the attacker,
    /// hurtDir set by indicateDamage for the camera
    /// tilt. No starter mob calls this yet; it is the
    /// exact OG path future attackers use.
    pub fn hurt_from(
        &mut self,
        damage: f32,
        death_message_key: &'static str,
        source_position: Vec3,
    ) -> HurtOutcome {
        self.hurt_with_source(
            damage,
            death_message_key,
            HurtSource::from_attacker(source_position),
        )
    }

    fn hurt_with_source(
        &mut self,
        damage: f32,
        death_message_key: &'static str,
        source: HurtSource,
    ) -> HurtOutcome {
        if self.abilities.invulnerable || self.living.is_dead_or_dying() {
            return HurtOutcome::default();
        }
        // Split borrow: living hurt may draw knockback
        // jitter from the entity random.
        let outcome = {
            let random: &mut dyn RandomSource = &mut self.random;
            self.living.hurt_with_source(damage, source, Some(random))
        };
        if outcome.died {
            self.death_message_key = Some(death_message_key);
            self.die();
        }
        // G12 LivingEntity hurtServer sound subset:
        // tookFullDamage -> death sound when dying, else
        // hurt sound by damage-type effects (DamageEffects:
        // drown -> hurt_drown, lava/on_fire burning ->
        // hurt_on_fire, default hurt). Local-player pitch
        // jitter is handleDamageEvent/entity-event-3.
        if outcome.took_full_damage {
            if outcome.died {
                self.sound_events.push(GameSoundEvent::Death);
            } else {
                let event = match death_message_key {
                    player::DEATH_MESSAGE_DROWN => sound_events::PLAYER_HURT_DROWN,
                    player::DEATH_MESSAGE_LAVA | player::DEATH_MESSAGE_ON_FIRE => {
                        sound_events::PLAYER_HURT_ON_FIRE
                    }
                    _ => sound_events::PLAYER_HURT,
                };
                self.sound_events.push(GameSoundEvent::Hurt { event });
            }
        }
        outcome
    }

    /// H OG ServerPlayer.die + Player.die subset
    /// (single dropAllDeathLoot — ServerPlayer.die does
    /// not call super.die): unless spectator, drop
    /// equipment/inventory scatter + XP orbs
    /// (getBaseExperienceReward = keepInventory or
    /// spectator ? 0 : min(experienceLevel*7, 100),
    /// isAlwaysExperienceDropper true) into the pending
    /// queues; deltaMovement =
    /// (-cos((hurtDir+yRot)*PI/180)*0.1, 0.1,
    /// -sin((hurtDir+yRot)*PI/180)*0.1); clearFire.
    /// Death message/stats/scoreboard deferred (menu
    /// layer owns the DeathScreen).
    fn die(&mut self) {
        if self.game_type != GameType::Spectator {
            if !self.keep_inventory {
                let eye = self.living.entity.get_eye_position();
                let drops = self.inventory.drop_all(eye, &mut self.random);
                self.pending_death_drops.extend(drops);
            }
            let reward = if self.keep_inventory {
                0
            } else {
                (self.experience_level * 7).min(100)
            };
            if reward > 0 {
                let pos = self.living.entity.position;
                let orbs = ExperienceOrb::award(pos, reward, &mut self.random);
                self.pending_experience_orbs.extend(orbs);
            }
        }
        let angle = (self.living.get_hurt_dir() + self.living.entity.y_rot)
            * (std::f32::consts::PI / 180.0);
        self.living.entity.set_delta_movement(Vec3::new(
            -angle.cos() as f64 * 0.1,
            0.1,
            -angle.sin() as f64 * 0.1,
        ));
        self.living.entity.clear_fire();
    }

    /// H OG LocalPlayer.tickDeath + entity event 60:
    /// deathTime++ while dead; on reaching exactly 20
    /// queue the 20-particle POOF burst
    /// (makePoofParticles). Returns true on that tick.
    /// Called by the platform death-screen tick and by
    /// tick_survival_timers via tick_with_difficulty —
    /// see tick_with_difficulty tail.
    pub fn tick_death(&mut self) -> bool {
        if self.living.tick_death() {
            let spawns = self.living.make_poof_particles(&mut self.random);
            let mut array = [(Vec3::ZERO, Vec3::ZERO); 20];
            array.copy_from_slice(&spawns);
            self.particle_events
                .push(ParticleEvent::Poof { spawns: array });
            return true;
        }
        false
    }

    /// OG Player.causeFallDamage: mayfly returns false;
    /// LivingEntity deals calculateFallDamage when > 0.
    pub fn cause_fall_damage(&mut self, fall_distance: f64, damage_modifier: f32) -> bool {
        if self.abilities.mayfly {
            return false;
        }
        let dmg = self
            .living
            .calculate_fall_damage(fall_distance, damage_modifier);
        if dmg > 0 {
            // G12 causeFallDamage: fall + block fall
            // sounds, then hurt() adds the hurt sound.
            self.sound_events.push(GameSoundEvent::FallDamage { dmg });
            self.hurt(dmg as f32, player::DEATH_MESSAGE_FALL);
            true
        } else {
            false
        }
    }

    pub fn get_score(&self) -> i32 {
        self.score
    }
    pub fn set_score(&mut self, value: i32) {
        self.score = value;
    }
    pub fn increase_score(&mut self, amount: i32) {
        self.score += amount;
    }
    pub fn get_xp_needed_for_next_level(&self) -> i32 {
        player::get_xp_needed_for_next_level(self.experience_level)
    }
    /// OG giveExperiencePoints incl. increaseScore. No G3
    /// caller grants XP (no orb sources); ported for state
    /// correctness, never faked on block break.
    pub fn give_experience_points(&mut self, points: i32) {
        self.increase_score(points);
        let (level, progress, total) = player::give_experience_points(
            self.experience_level,
            self.experience_progress,
            self.total_experience,
            points,
        );
        self.experience_level = level;
        self.experience_progress = progress;
        self.total_experience = total;
    }
    pub fn give_experience_levels(&mut self, amount: i32) {
        let (level, progress, total) = player::give_experience_levels(
            self.experience_level,
            self.experience_progress,
            self.total_experience,
            amount,
        );
        self.experience_level = level;
        self.experience_progress = progress;
        self.total_experience = total;
        // G12 Player.giveExperienceLevels levelup sound:
        // amount > 0, level % 5 == 0, lastLevelUpTime
        // < tickCount - 100; vol = level > 30 ? 1 :
        // level / 30, played at vol * 0.75 pitch 1.
        // No starter XP source calls this yet (stated).
        let tick_count = self.living.entity.tick_count;
        if amount > 0
            && self.experience_level % 5 == 0
            && (self.last_level_up_time as f32) < tick_count as f32 - 100.0
        {
            let vol = if self.experience_level > 30 {
                1.0
            } else {
                self.experience_level as f32 / 30.0
            };
            self.sound_events
                .push(GameSoundEvent::LevelUp { volume: vol * 0.75 });
            self.last_level_up_time = tick_count;
        }
    }

    /// OG respawn subset (ServerPlayer.restoreFrom with
    /// restoreAll=false + spawn teleport): health full,
    /// fresh FoodData, air full, timers cleared; inventory,
    /// XP and score transfer only under keepInventory
    /// (default false) or spectator — otherwise cleared
    /// (H: the stacks/XP were already dropped as item/
    /// orb entities at the death spot by die()).
    /// Position/rotation = world spawn.
    pub fn respawn(&mut self, spawn: Vec3, keep_inventory: bool) {
        self.living.set_health(self.living.get_max_health());
        self.living.dead = false;
        // G11 resetPos/respawn: deathTime 0, pose standing.
        self.living.death_time = 0;
        self.living.hurt_dir = 0.0;
        self.avatar_state.reset_bob();
        self.living.hurt_time = 0;
        self.living.hurt_duration = 0;
        self.living.damage_cooldown_time = 0;
        self.living.last_hurt = 0.0;
        self.living.absorption_amount = 0.0;
        self.food_data = FoodData::new();
        self.death_message_key = None;
        self.take_xp_delay = 0;
        if !(keep_inventory || self.keep_inventory) && self.game_type != GameType::Spectator {
            for slot in 0..self.inventory.get_container_size() {
                self.inventory.set_item(
                    slot,
                    crate::net::minecraft::world::item::item_stack::ItemStack::EMPTY,
                );
            }
            self.inventory.set_selected_slot(0);
            self.experience_level = 0;
            self.total_experience = 0;
            self.experience_progress = 0.0;
            self.score = 0;
        }
        let e = &mut self.living.entity;
        e.set_pos(spawn);
        e.position_o = spawn;
        e.set_delta_movement(Vec3::ZERO);
        e.set_rotation(0.0, 0.0);
        e.y_rot_o = 0.0;
        e.x_rot_o = 0.0;
        e.fall_distance = 0.0;
        e.pending_fall_distance = 0.0;
        e.air_supply = e.get_max_air_supply();
        e.swimming = false;
        e.pose = Pose::Standing;
        e.swim_amount = 0.0;
        e.swim_amount_o = 0.0;
        e.staying_on_ground_surface = false;
        self.crouching = false;
        e.in_water = false;
        e.eye_in_water = false;
        e.fluid_height = 0.0;
        e.in_lava = false;
        e.eye_in_lava = false;
        e.lava_height = 0.0;
        e.remaining_fire_ticks = 0;
        e.height = player::HEIGHT;
        e.eye_height = player::EYE_HEIGHT;
        self.water_vision_time = 0;
        self.living.set_sprinting(false);
    }
    /// G11 OG Player.canPlayerFitWithinBlocksAndEntitiesWhen:
    /// no collision for the pose dimensions box at the
    /// current position, deflated 1e-7 (starter full-cube
    /// colliders; entity collision deferred, stated).
    pub fn can_fit_when(&self, world: &dyn CollisionWorld, pose: Pose) -> bool {
        let dims = avatar::get_default_dimensions(pose);
        let e = &self.living.entity;
        let half = dims.width as f64 / 2.0;
        let bb = crate::net::minecraft::world::phys::aabb::Aabb::new(
            e.position.x - half,
            e.position.y,
            e.position.z - half,
            e.position.x + half,
            e.position.y + dims.height as f64,
            e.position.z + half,
        );
        let bb = crate::net::minecraft::world::phys::aabb::Aabb::new(
            bb.min_x + 1.0e-7,
            bb.min_y + 1.0e-7,
            bb.min_z + 1.0e-7,
            bb.max_x - 1.0e-7,
            bb.max_y - 1.0e-7,
            bb.max_z - 1.0e-7,
        );
        crate::net::minecraft::world::entity::entity::collect_colliders(world, bb).is_empty()
    }

    /// G11 OG Player.getDesiredPose subset: sleeping /
    /// fall-flying / spin-attack have no starter source;
    /// swimming -> SWIMMING, shift && !flying ->
    /// CROUCHING, else STANDING. Dying -> DYING
    /// (LivingEntity.die setPose).
    fn desired_pose(&self) -> Pose {
        if self.living.is_dead_or_dying() {
            Pose::Dying
        } else if self.living.entity.swimming {
            Pose::Swimming
        } else if self.is_shift_key_down() && !self.abilities.flying {
            Pose::Crouching
        } else {
            Pose::Standing
        }
    }

    /// G11 OG Player.updatePlayerPose: only when the
    /// swimming box fits; desired pose if it fits (or
    /// spectator), else CROUCHING if that fits, else
    /// SWIMMING (forced crawl under a 1-block gap).
    /// Applies Avatar dimensions (width/height/eye) —
    /// crouch 1.5/eye 1.27, swim 0.6/eye 0.4, standing
    /// 1.8/eye 1.62, dying 0.2/eye 1.62. Camera eye
    /// smoothing (Camera.tick 0.5 lerp) turns the eye
    /// step into the sneak/swim camera glide.
    pub fn update_player_pose(&mut self, world: &dyn CollisionWorld) {
        if !self.can_fit_when(world, Pose::Swimming) {
            return;
        }
        let desired = self.desired_pose();
        let actual = if self.game_type == GameType::Spectator || self.can_fit_when(world, desired) {
            desired
        } else if self.can_fit_when(world, Pose::Crouching) {
            Pose::Crouching
        } else {
            Pose::Swimming
        };
        let dims = avatar::get_default_dimensions(actual);
        let e = &mut self.living.entity;
        e.pose = actual;
        e.width = dims.width;
        e.height = dims.height;
        e.eye_height = dims.eye_height;
    }

    /// G11 OG AbstractClientPlayer.updateBob, called at
    /// aiStep before travel (delta movement is the
    /// pre-move velocity, exactly as OG).
    fn update_bob(&mut self) {
        let e = &self.living.entity;
        let horizontal = (e.delta_movement.x * e.delta_movement.x
            + e.delta_movement.z * e.delta_movement.z)
            .sqrt();
        let t_bob = abstract_client_player::bob_target(
            e.on_ground(),
            self.living.is_dead_or_dying(),
            e.swimming,
            horizontal,
        );
        self.avatar_state.update_bob(t_bob);
    }

    /// G9 LivingEntity.baseTick air/drowning (server
    /// subset): eye in water decrements air (300 max),
    /// at -20 reset to 0 and hurt 2.0 drown; otherwise
    /// refill +4/tick. Creative invulnerable does not
    /// drown. waterVisionTime +1 submerged / -10 else,
    /// clamped 0..600 (spectator +10).
    fn tick_air_supply(&mut self) {
        let eye_in_water = self.living.entity.eye_in_water;
        if eye_in_water {
            let gain = if self.game_type == GameType::Spectator {
                10
            } else {
                1
            };
            self.water_vision_time = (self.water_vision_time + gain).clamp(0, 600);
        } else {
            self.water_vision_time = (self.water_vision_time - 10).clamp(0, 600);
        }
        if self.living.is_dead_or_dying() {
            return;
        }
        if eye_in_water && !self.abilities.invulnerable {
            self.living.entity.air_supply -= 1;
            if self.living.entity.air_supply <= -20 {
                self.living.entity.air_supply = 0;
                self.hurt(2.0, player::DEATH_MESSAGE_DROWN);
            }
        } else if self.living.entity.air_supply < self.living.entity.get_max_air_supply() {
            let max = self.living.entity.get_max_air_supply();
            self.living.entity.air_supply = (self.living.entity.air_supply + 4).min(max);
        }
    }

    /// G10 lava/fire tick (OG LavaFluid.entityInside +
    /// WaterFluid.entityInside EXTINGUISH + Entity
    /// .baseTick fire): in lava, ignite 15 s (300 ticks)
    /// then lavaHurt 4.0 (damage cooldown gates repeats;
    /// exhaustion 0.1 when damage lands); in water,
    /// clearFire. Then remainingFireTicks > 0: onFire
    /// damage 1.0 when remaining % 20 == 0 and not in
    /// lava, decrement. Player is not fireImmune;
    /// creative invulnerable blocks the damage via
    /// hurt() but ignition still applies (OG exact).
    /// GENERIC_BURN + extinguish sounds G12.
    fn tick_fire(&mut self) {
        if self.extinguish_sound_cooldown > 0 {
            self.extinguish_sound_cooldown -= 1;
        }
        if self.living.is_dead_or_dying() {
            return;
        }
        if self.living.entity.in_lava {
            self.living.entity.lava_ignite();
            let outcome = self.hurt(
                crate::net::minecraft::world::level::material::lava_fluid::LAVA_HURT_DAMAGE,
                player::DEATH_MESSAGE_LAVA,
            );
            if outcome.applied > 0.0 {
                self.cause_food_exhaustion(player::EXHAUSTION_LAVA);
                // G12 Entity.lavaHurt GENERIC_BURN.
                self.sound_events.push(GameSoundEvent::GenericBurn);
            }
        }
        if self.living.entity.in_water {
            let was_on_fire = self.living.entity.remaining_fire_ticks > 0;
            self.living.entity.clear_fire();
            // G12 playEntityOnFireExtinguishedSound
            // (cooldown 20 ticks).
            if was_on_fire && self.extinguish_sound_cooldown <= 0 {
                self.extinguish_sound_cooldown = 20;
                self.sound_events.push(GameSoundEvent::ExtinguishFire);
            }
        }
        let remaining = self.living.entity.remaining_fire_ticks;
        if remaining > 0 {
            if remaining % 20 == 0 && !self.living.entity.in_lava {
                self.hurt(1.0, player::DEATH_MESSAGE_ON_FIRE);
            }
            self.living.entity.remaining_fire_ticks = remaining - 1;
        }
    }

    /// OG LocalPlayer.getWaterVision.
    pub fn get_water_vision(&self) -> f32 {
        if !self.living.entity.eye_in_water {
            return 0.0;
        }
        if self.water_vision_time >= 600 {
            return 1.0;
        }
        let a = (self.water_vision_time as f32 / 100.0).clamp(0.0, 1.0) * 0.6;
        let b = ((self.water_vision_time as f32 - 100.0) / 500.0).clamp(0.0, 1.0) * 0.39999998;
        a + b
    }

    fn ai_step(&mut self, world: &dyn CollisionWorld) {
        if self.sprint_trigger_time > 0 {
            self.sprint_trigger_time -= 1;
        }
        let has_forward_impulse = self.input.has_forward_impulse();
        let was_jumping = self.prev_jump;
        // G11 OG LocalPlayer crouching: !flying &&
        // !swimming && canFit(CROUCHING) && (shift ||
        // !canFit(STANDING)) — forced crouch under a low
        // ceiling keeps sneak speed without shift.
        // (Passenger/sleeping terms: no starter source.)
        self.crouching = !self.abilities.flying
            && !self.living.entity.swimming
            && self.can_fit_when(world, Pose::Crouching)
            && (self.is_shift_key_down() || !self.can_fit_when(world, Pose::Standing));
        // G11 sneak edge back-off gate
        // (isStayingOnGroundSurface = shift, !flying).
        self.living.entity.staying_on_ground_surface =
            self.is_shift_key_down() && !self.abilities.flying;
        // Shift in water sinks (goDownInWater).
        if self.is_shift_key_down() && self.living.entity.in_water && !self.abilities.flying {
            self.living.go_down_in_water();
        }
        if self.input.key_presses.shift || self.input.key_presses.backward {
            self.sprint_trigger_time = 0;
        }
        // canStartSprinting subset: forward impulse, not
        // crouching, and G3 hasEnoughFoodToDoExhaustive-
        // Manoeuvres (food > 6 or mayfly; blindness deferred).
        // canStartSprinting: eye-in-swimmable allows start
        // even at low speed (forward impulse still needed
        // in this subset).
        let can_start = has_forward_impulse
            && !self.crouching
            && (self.food_data.has_enough_food()
                || self.abilities.mayfly
                || self.living.entity.eye_in_water);
        if can_start && self.input.key_presses.sprint {
            self.living.set_sprinting(true);
        }
        if self.living.is_sprinting() && (!has_forward_impulse || self.crouching) {
            self.living.set_sprinting(false);
        }
        // G5 creative flight toggle (LocalPlayer.aiStep):
        // double jump-press within jumpTriggerTime.
        let mut just_toggled_flight = false;
        if self.abilities.mayfly {
            if self.game_type == GameType::Spectator {
                if !self.abilities.flying {
                    self.abilities.flying = true;
                    just_toggled_flight = true;
                }
            } else if !was_jumping && self.input.key_presses.jump && !self.living.entity.swimming {
                if self.jump_trigger_time == 0 {
                    self.jump_trigger_time = player::JUMP_TRIGGER_TIME;
                } else {
                    self.abilities.flying = !self.abilities.flying;
                    if self.abilities.flying && self.living.entity.on_ground() {
                        self.living.jump_from_ground();
                    }
                    just_toggled_flight = true;
                    self.jump_trigger_time = 0;
                }
            }
        }
        let _ = just_toggled_flight;
        // G5 flying vertical input (jump up / shift down;
        // touch JUMP/SNEAK buttons are these keys).
        if self.abilities.flying {
            let mut input_ya = 0;
            if self.input.key_presses.shift {
                input_ya -= 1;
            }
            if self.input.key_presses.jump {
                input_ya += 1;
            }
            if input_ya != 0 {
                let dy = player::flying_vertical_delta(&self.abilities, input_ya);
                self.living
                    .entity
                    .add_delta_movement(Vec3::new(0.0, dy, 0.0));
            }
            // Player.aiStep: resetFallDistance while flying.
            self.living.entity.reset_fall_distance();
            self.living.entity.pending_fall_distance = 0.0;
        }
        // Player.aiStep jumpTriggerTime decrement.
        if self.jump_trigger_time > 0 {
            self.jump_trigger_time -= 1;
        }
        self.prev_jump = self.input.key_presses.jump;
        // G11 AbstractClientPlayer.aiStep: updateBob
        // before super.aiStep travel.
        self.update_bob();
        self.apply_input();
        self.living.flying = self.abilities.flying;
        let flying_speed = player::get_flying_speed(&self.abilities, self.living.is_sprinting());
        self.living
            .ai_step(world, player::MOVEMENT_SPEED, true, Some(flying_speed));
        // LocalPlayer.aiStep tail: landing ends flight
        // (except spectator).
        if self.living.entity.on_ground()
            && self.abilities.flying
            && self.game_type != GameType::Spectator
        {
            self.abilities.flying = false;
            self.living.flying = false;
        }
        if self.living.entity.horizontal_collision && self.living.is_sprinting() {
            // shouldStopRunSprinting subset (minor collision
            // distinction deferred).
            self.living.set_sprinting(false);
        }
    }
    /// C7 playable-base starter loadout (stated scope decision,
    /// DECISIONS.md): survival rules with a granted hotbar of
    /// 64 each of the nine starter blocks. OG survival spawn
    /// inventory is empty; this grant is not OG spawn behaviour.
    pub fn grant_starter_loadout(&mut self) {
        let loadout = [
            items::GRASS_BLOCK,
            items::DIRT,
            items::STONE,
            items::COBBLESTONE,
            items::OAK_PLANKS,
            items::OAK_LOG,
            items::OAK_LEAVES,
            items::GLASS,
            items::SAND,
        ];
        for (slot, item_id) in loadout.iter().enumerate() {
            self.inventory.set_item(slot, ItemStack::new(*item_id, 64));
        }
        self.inventory.set_selected_slot(0);
    }
    /// Render-interpolated eye position (partial tick).
    pub fn interpolated_eye(&self, partial_tick: f32) -> Vec3 {
        self.interpolated_eye_with_height(partial_tick, self.living.entity.eye_height)
    }

    /// G11 Camera.alignWithEntity eye: interpolated
    /// position + interpolated smoothed eyeHeight
    /// (CameraAnimState), the sneak/swim glide.
    pub fn interpolated_eye_with_height(&self, partial_tick: f32, eye_height: f32) -> Vec3 {
        let e = &self.living.entity;
        let t = partial_tick as f64;
        Vec3::new(
            e.position_o.x + (e.position.x - e.position_o.x) * t,
            e.position_o.y + (e.position.y - e.position_o.y) * t + eye_height as f64,
            e.position_o.z + (e.position.z - e.position_o.z) * t,
        )
    }
}

/// OG modifyInputSpeedForSquareMovement.
pub fn modify_input_speed_for_square_movement(input: Vec2) -> Vec2 {
    let length = input.length();
    if length <= 0.0 {
        return input;
    }
    let direction = input.scale(1.0 / length);
    let distance = distance_to_unit_square(direction);
    let modified_length = (length * distance).min(1.0);
    direction.scale(modified_length)
}

fn distance_to_unit_square(direction: Vec2) -> f32 {
    let dx = direction.x.abs();
    let dy = direction.y.abs();
    let tan = if dy > dx { dx / dy } else { dy / dx };
    mth::sqrt(1.0 + tan * tan)
}
