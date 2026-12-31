//! Partial port of `net/minecraft/world/entity/LivingEntity`
//! — C6, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-30 (tools/evidence_c6.py).
//! Subset: speed/sprinting (+0.3 ADD_MULTIPLIED_TOTAL modifier),
//! jumping/noJumpDelay=10, jumpFromGround (jump strength 0.42F,
//! sprint boost 0.2), travelInAir (block friction, gravity
//! 0.08, air drag 0.91 horizontal / 0.98 vertical,
//! getFrictionInfluencedSpeed 0.21600002F/(f^3), flying speed
//! 0.02F), aiStep movement-threshold + jump + travel order,
//! maxUpStep from STEP_HEIGHT 0.6. G9: travelInWater
//! (slowDown sprint 0.9 / 0.8, moveRelative 0.02, drag
//! (slowDown, 0.8, slowDown), fluid falling adjustment
//! minus gravity/16 with -0.003 equilibrium),
//! jumpInLiquid plus 0.04, goDownInWater minus 0.04,
//! jumpOutOfFluid 0.3,
//! Player swim look-Y adjustment. G10: travelInLava
//! (moveRelative 0.02; deep: scale drag 0.5; shallow:
//! multiply (0.5, LAVA_SHALLOW_VERTICAL_DRAG 0.8, 0.5)
//! plus fluid falling adjustment; then minus gravity/4;
//! jumpOutOfFluid). Elytra, climbable, effects,
//! equipment deferred.

use super::ai::attributes::attributes as attr;
use super::entity::{CollisionWorld, Entity};
use super::mover_type::MoverType;
use super::walk_animation_state::WalkAnimationState;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::damagesource::combat_rules;
use crate::net::minecraft::world::phys::vec3::Vec3;

pub const BASE_HORIZONTAL_AIR_DRAG: f32 = 0.91;
pub const BASE_VERTICAL_AIR_DRAG: f32 = 0.98;
/// SPEED_MODIFIER_SPRINTING amount (ADD_MULTIPLIED_TOTAL).
pub const SPRINTING_SPEED_MODIFIER: f32 = 0.3;

#[derive(Clone, Debug)]
pub struct LivingEntity {
    pub entity: Entity,
    pub speed: f32,
    pub jumping: bool,
    pub no_jump_delay: i32,
    pub sprinting: bool,
    pub xxa: f32,
    pub yya: f32,
    pub zza: f32,
    /// G3 OG health (DATA_HEALTH_ID), init getMaxHealth().
    pub health: f32,
    /// G3 OG absorptionAmount (clamped to MAX_ABSORPTION,
    /// default 0, so absorption hearts need an effect/item
    /// source that does not exist yet).
    pub absorption_amount: f32,
    /// G3 OG hurtTime/hurtDuration (10 ticks on full hurt).
    pub hurt_time: i32,
    pub hurt_duration: i32,
    /// G3 OG damageCooldownTime: 20 on full hurt; while
    /// above 10 only damage above lastHurt applies (the
    /// OG invulnerability window). Decremented per tick
    /// (ServerPlayer.tick for the player).
    pub damage_cooldown_time: i32,
    /// G3 OG lastHurt.
    pub last_hurt: f32,
    /// G3 OG dead flag (die() once).
    pub dead: bool,
    /// G3 ARMOR attribute value (default 0; equipment
    /// modifiers deferred, so getArmorValue() is 0 for the
    /// starter player and armor icons stay hidden).
    pub armor: f64,
    /// H ARMOR_TOUGHNESS attribute value (default 0;
    /// CombatRules.getDamageAfterAbsorb input).
    pub armor_toughness: f64,
    /// H KNOCKBACK_RESISTANCE attribute value (default
    /// 0; knockback power *= 1 - resistance).
    pub knockback_resistance: f64,
    /// G3: set by jump_from_ground, consumed by the player
    /// tick for ServerPlayer jump exhaustion (0.05/0.2).
    pub just_jumped: bool,
    /// G5: Player abilities.flying mirrored for travel
    /// (OG Player.travel branch; LivingEntity itself has
    /// no flying flag — set by LocalPlayer each tick).
    pub flying: bool,
    /// G7 OG walkAnimation / yBodyRot / yHeadRot (+old).
    pub walk_animation: WalkAnimationState,
    pub y_body_rot: f32,
    pub y_body_rot_o: f32,
    pub y_head_rot: f32,
    pub y_head_rot_o: f32,
    /// G7 OG SwingState (WHACK, duration 6) + hand.
    pub swing_ticks: i32,
    pub swing_animation: f32,
    pub swing_animation_old: f32,
    pub swinging: bool,
    pub swing_left_hand: bool,
    /// G7 OG attackStrengthTicker / itemSwapTicker.
    pub attack_strength_ticker: i32,
    pub item_swap_ticker: i32,
    /// G11 OG LivingEntity.deathTime (tickDeath++ while
    /// deadOrDying; LocalPlayer removes at 20 — here the
    /// DeathScreen owns respawn, so it keeps counting
    /// and render formulas clamp at 20, stated).
    pub death_time: i32,
    /// G11 OG Player.hurtDir (animateHurt yaw; 0 for
    /// environmental sources with no attacker position).
    pub hurt_dir: f32,
}

/// G3 outcome of one hurtServer/actuallyHurt subset call.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HurtOutcome {
    /// Damage that reached health (after cooldown delta and
    /// absorption); 0 when the cooldown rejected it.
    pub applied: f32,
    pub took_full_damage: bool,
    pub died: bool,
}

/// H damage-source tag outcomes (DamageSource subset):
/// the four DamageTypeTags gates hurtServer consults for
/// the starter sources, traced from the JAR tag data
/// (data/minecraft/tags/damage_type/*.json, 2026-12-31):
/// fall/drown/starve/on_fire/generic are in
/// bypasses_armor AND no_knockback; lava is in
/// no_knockback only (armor reduces lava); none of the
/// environmental sources bypass cooldown (only
/// generic_kill) or invulnerability (out_of_world /
/// generic_kill). Attacker sources (mob/player hits)
/// carry a source position and none of the bypasses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HurtSource {
    pub bypasses_cooldown: bool,
    pub bypasses_armor: bool,
    pub bypasses_invulnerability: bool,
    pub no_knockback: bool,
    /// OG DamageSource.getSourcePosition (attacker
    /// position); None for environmental sources.
    pub source_position: Option<Vec3>,
}

impl HurtSource {
    /// Environmental source with the given armor outcome
    /// (no knockback, no bypasses beyond armor).
    pub fn environmental(bypasses_armor: bool) -> Self {
        Self {
            bypasses_cooldown: false,
            bypasses_armor,
            bypasses_invulnerability: false,
            no_knockback: true,
            source_position: None,
        }
    }
    /// Attacker hit from `source_position` (mob/player
    /// melee subset: armor applies, knockback 0.4,
    /// hurtDir from indicateDamage).
    pub fn from_attacker(source_position: Vec3) -> Self {
        Self {
            bypasses_cooldown: false,
            bypasses_armor: false,
            bypasses_invulnerability: false,
            no_knockback: false,
            source_position: Some(source_position),
        }
    }
}

impl LivingEntity {
    pub fn new(entity: Entity, base_speed: f32) -> Self {
        Self {
            entity,
            speed: base_speed,
            jumping: false,
            no_jump_delay: 0,
            sprinting: false,
            xxa: 0.0,
            yya: 0.0,
            zza: 0.0,
            health: attr::MAX_HEALTH_DEFAULT as f32,
            absorption_amount: 0.0,
            hurt_time: 0,
            hurt_duration: 0,
            damage_cooldown_time: 0,
            last_hurt: 0.0,
            dead: false,
            armor: attr::ARMOR_DEFAULT,
            armor_toughness: attr::ARMOR_TOUGHNESS_DEFAULT,
            knockback_resistance: attr::KNOCKBACK_RESISTANCE_DEFAULT,
            just_jumped: false,
            flying: false,
            walk_animation: WalkAnimationState::new(),
            y_body_rot: 0.0,
            y_body_rot_o: 0.0,
            y_head_rot: 0.0,
            y_head_rot_o: 0.0,
            swing_ticks: 0,
            swing_animation: 0.0,
            swing_animation_old: 0.0,
            swinging: false,
            swing_left_hand: false,
            attack_strength_ticker: 0,
            item_swap_ticker: 0,
            death_time: 0,
            hurt_dir: 0.0,
        }
    }
    /// OG getSpeed with sprint modifier applied to the
    /// MOVEMENT_SPEED attribute value (base supplied at
    /// construction; Player base 0.1F).
    pub fn get_speed(&self, base_movement_speed: f32) -> f32 {
        if self.sprinting {
            base_movement_speed * (1.0 + SPRINTING_SPEED_MODIFIER)
        } else {
            base_movement_speed
        }
    }
    pub fn set_sprinting(&mut self, sprinting: bool) {
        self.sprinting = sprinting;
    }
    pub fn is_sprinting(&self) -> bool {
        self.sprinting
    }
    pub fn max_up_step(&self) -> f32 {
        attr::STEP_HEIGHT_DEFAULT as f32
    }
    pub fn get_jump_power(&self) -> f32 {
        // jumpStrength * blockJumpFactor(1.0 starter) + boost(0)
        attr::JUMP_STRENGTH_DEFAULT
    }
    pub fn jump_from_ground(&mut self) {
        let jump_power = self.get_jump_power();
        if jump_power <= 1.0e-5 {
            return;
        }
        self.just_jumped = true;
        let movement = self.entity.delta_movement;
        self.entity.delta_movement =
            Vec3::new(movement.x, (jump_power as f64).max(movement.y), movement.z);
        if self.sprinting {
            let angle = self.entity.y_rot * (std::f32::consts::PI / 180.0);
            self.entity.add_delta_movement(Vec3::new(
                -mth::sin(angle as f64) as f64 * 0.2,
                0.0,
                mth::cos(angle as f64) as f64 * 0.2,
            ));
        }
    }
    fn get_friction_influenced_speed(
        &self,
        block_friction: f32,
        base_speed: f32,
        flying_speed: Option<f32>,
    ) -> f32 {
        if self.entity.on_ground() {
            if block_friction > 0.6 {
                self.get_speed(base_speed)
                    * (0.21600002 / (block_friction * block_friction * block_friction))
            } else {
                self.get_speed(base_speed)
            }
        } else {
            // OG getFlyingSpeed: Player override (G5) is
            // abilities flyingSpeed (x2 sprinting) while
            // flying, else sprint 0.025999999F / 0.02F;
            // caller passes the Player value. Non-player
            // default 0.02F.
            flying_speed.unwrap_or(0.02)
        }
    }
    /// OG getMaxHealth: MAX_HEALTH attribute (20 default;
    /// modifiers deferred).
    pub fn get_max_health(&self) -> f32 {
        attr::MAX_HEALTH_DEFAULT as f32
    }
    pub fn get_health(&self) -> f32 {
        self.health
    }
    /// OG setHealth: clamp 0..maxHealth.
    pub fn set_health(&mut self, health: f32) {
        self.health = health.clamp(0.0, self.get_max_health());
    }
    pub fn get_absorption_amount(&self) -> f32 {
        self.absorption_amount
    }
    /// OG setAbsorptionAmount: clamp 0..maxAbsorption (0).
    pub fn set_absorption_amount(&mut self, amount: f32) {
        self.absorption_amount = amount.clamp(0.0, attr::MAX_ABSORPTION_DEFAULT as f32);
    }
    pub fn is_dead_or_dying(&self) -> bool {
        self.health <= 0.0 || self.dead
    }
    pub fn was_hurt_recently(&self) -> bool {
        self.hurt_time > 0
    }
    /// OG heal: only when health > 0, clamped by setHealth.
    pub fn heal(&mut self, heal: f32) {
        if self.health > 0.0 {
            self.set_health(self.health + heal);
        }
    }
    /// OG healNaturally / canHealNaturally.
    pub fn can_heal_naturally(&self) -> bool {
        self.health > 0.0 && self.health < self.get_max_health()
    }
    pub fn heal_naturally(&mut self, heal: f32) {
        if heal > 0.0 && self.can_heal_naturally() {
            self.set_health((self.health + heal).min(self.get_max_health()));
        }
    }
    /// OG getArmorValue: floor(ARMOR attribute).
    pub fn get_armor_value(&self) -> i32 {
        self.armor.floor() as i32
    }
    /// OG calculateFallPower: fallDistance + 1e-6 -
    /// SAFE_FALL_DISTANCE (3.0).
    pub fn calculate_fall_power(&self, fall_distance: f64) -> f64 {
        fall_distance + 1.0e-6 - attr::SAFE_FALL_DISTANCE_DEFAULT
    }
    /// OG calculateFallDamage: floor(power * modifier *
    /// FALL_DAMAGE_MULTIPLIER). Note OG does not clamp at
    /// zero here; causeFallDamage only hurts when dmg > 0,
    /// so a 3-block fall (power ~1e-6) floors to 0 and a
    /// 4-block fall deals 1.
    pub fn calculate_fall_damage(&self, fall_distance: f64, damage_modifier: f32) -> i32 {
        let base = self.calculate_fall_power(fall_distance);
        (base * damage_modifier as f64 * attr::FALL_DAMAGE_MULTIPLIER_DEFAULT).floor() as i32
    }
    /// Legacy wrapper: generic environmental damage
    /// (generic is in bypasses_armor + no_knockback).
    pub fn hurt(&mut self, damage: f32, bypasses_cooldown: bool) -> HurtOutcome {
        let mut source = HurtSource::environmental(true);
        source.bypasses_cooldown = bypasses_cooldown;
        self.hurt_with_source(damage, source, None)
    }

    /// OG hurtServer + actuallyHurt subset (H damage):
    /// invulnerableTime gate (Entity.isInvulnerableToBase:
    /// temporarily invulnerable and not
    /// bypasses_invulnerability; note 26.4.1 hurt does
    /// NOT set invulnerableTime — the 20-tick window is
    /// damageCooldownTime, verified by caller search),
    /// dead check, negative clamp, NaN/infinite ->
    /// Float.MAX_VALUE, damage-cooldown window (>10:
    /// only the excess over lastHurt applies, no
    /// hurtTime reset, no knockback), actuallyHurt
    /// (CombatRules armor absorb unless bypasses_armor,
    /// magic absorb is identity with no enchantments,
    /// absorption soak, health subtraction), then on
    /// tookFullDamage the default knockback 0.4 +
    /// indicateDamage hurtDir unless no_knockback.
    /// `random` feeds the knockback zero-direction
    /// jitter; None skips knockback (environmental
    /// callers). Blocking/shield, helmet, freezing
    /// multiplier, totem, combat tracker, stats and
    /// criteria deferred (no starter source).
    pub fn hurt_with_source(
        &mut self,
        damage: f32,
        source: HurtSource,
        random: Option<&mut dyn RandomSource>,
    ) -> HurtOutcome {
        if self.entity.invulnerable_time > 0 && !source.bypasses_invulnerability {
            return HurtOutcome::default();
        }
        if self.is_dead_or_dying() {
            return HurtOutcome::default();
        }
        let mut damage = damage.max(0.0);
        if damage.is_nan() || damage.is_infinite() {
            damage = f32::MAX;
        }
        let (mut dmg, took_full) = if self.damage_cooldown_time > 10 && !source.bypasses_cooldown {
            if damage <= self.last_hurt {
                return HurtOutcome::default();
            }
            let excess = damage - self.last_hurt;
            self.last_hurt = damage;
            (excess, false)
        } else {
            self.last_hurt = damage;
            self.damage_cooldown_time = 20;
            // G11 handleDamageEvent/animateHurt subset:
            // hurtDuration/hurtTime 10 and
            // walkAnimation.setSpeed(1.5F) (the walk
            // cycle lurches on hurt, then the 0.4
            // update relaxes it).
            self.animate_hurt(self.hurt_dir);
            self.walk_animation.set_speed(1.5);
            (damage, true)
        };
        // actuallyHurt: getDamageAfterArmorAbsorb (unless
        // bypasses_armor) with getArmorValue() floored +
        // ARMOR_TOUGHNESS raw; getDamageAfterMagicAbsorb
        // identity (no resistance effect / enchantment
        // protection yet); absorption soaks next.
        if !source.bypasses_armor {
            dmg = combat_rules::get_damage_after_absorb(
                dmg,
                self.get_armor_value() as f32,
                self.armor_toughness as f32,
            );
        }
        let original = dmg;
        dmg = (dmg - self.absorption_amount).max(0.0);
        self.absorption_amount -= original - dmg;
        if dmg != 0.0 {
            self.set_health(self.health - dmg);
            // OG actuallyHurt tail setAbsorptionAmount(
            // absorption - healthDamage): a clamp no-op
            // in OG (absorption is already 0 whenever
            // health damage lands), kept for traceability
            // through the clamped setter.
            let absorption = self.absorption_amount;
            self.set_absorption_amount(absorption - dmg);
        }
        // tookFullDamage knockback (dealDefaultKnockback
        // 0.4; blocked=false in this subset). OG runs it
        // before the death check, so a killing blow
        // still knocks back; Player.die then overwrites
        // deltaMovement (LocalPlayer::die).
        if took_full && !source.no_knockback {
            if let Some(random) = random {
                self.deal_default_knockback(source.source_position, random);
            }
        }
        let died = self.is_dead_or_dying() && !self.dead;
        if died {
            self.dead = true;
        }
        HurtOutcome {
            applied: dmg,
            took_full_damage: took_full,
            died,
        }
    }

    /// OG dealDefaultKnockback (non-projectile subset):
    /// xd/zd = source position - victim position (0,0
    /// with no source position), knockback(0.4, xd, zd),
    /// then indicateDamage(xd, zd) when not blocked.
    pub fn deal_default_knockback(
        &mut self,
        source_position: Option<Vec3>,
        random: &mut dyn RandomSource,
    ) {
        let (mut xd, mut zd) = (0.0, 0.0);
        if let Some(pos) = source_position {
            xd = pos.x - self.entity.position.x;
            zd = pos.z - self.entity.position.z;
        }
        self.knockback(0.4, xd, zd, random);
        self.indicate_damage(xd, zd);
    }

    /// OG knockback(power, xd, zd): power *=
    /// 1 - KNOCKBACK_RESISTANCE; no-op at power <= 0;
    /// near-zero direction re-rolled as
    /// (rand-rand)*0.01 per axis until xd^2+zd^2 >=
    /// 1e-5; delta = (dx/2 - dir.x*power,
    /// onGround ? min(0.4, dy/2 + power) : dy,
    /// dz/2 - dir.z*power) with dir normalized (xd,0,zd).
    pub fn knockback(
        &mut self,
        power: f64,
        mut xd: f64,
        mut zd: f64,
        random: &mut dyn RandomSource,
    ) {
        let power = power * (1.0 - self.knockback_resistance);
        if power <= 0.0 {
            return;
        }
        while xd * xd + zd * zd < 1.0e-5 {
            xd = (random.next_double() - random.next_double()) * 0.01;
            zd = (random.next_double() - random.next_double()) * 0.01;
        }
        let delta_vector = Vec3::new(xd, 0.0, zd).normalize().scale(power);
        let movement = self.entity.delta_movement;
        let y = if self.entity.on_ground() {
            (movement.y / 2.0 + power).min(0.4)
        } else {
            movement.y
        };
        self.entity.set_delta_movement(Vec3::new(
            movement.x / 2.0 - delta_vector.x,
            y,
            movement.z / 2.0 - delta_vector.z,
        ));
    }

    /// OG ServerPlayer.indicateDamage: hurtDir =
    /// atan2(zd, xd) in degrees - yRot (the yaw the
    /// client animateHurt / GameRenderer.bobHurt tilt
    /// rotates around). LivingEntity base is a no-op;
    /// the player override is the one ported here.
    pub fn indicate_damage(&mut self, xd: f64, zd: f64) {
        self.hurt_dir = (zd.atan2(xd) * 180.0 / std::f64::consts::PI) as f32 - self.entity.y_rot;
    }
    /// G11 OG LivingEntity.animateHurt + Player
    /// .animateHurt: hurtDuration = hurtTime = 10,
    /// hurtDir = yaw.
    pub fn animate_hurt(&mut self, yaw: f32) {
        self.hurt_duration = 10;
        self.hurt_time = self.hurt_duration;
        self.hurt_dir = yaw;
    }

    /// G11 OG getHurtDir (Player override; LivingEntity
    /// base returns 0).
    pub fn get_hurt_dir(&self) -> f32 {
        self.hurt_dir
    }

    /// G11 OG getSwimAmount(partial): lerp swimAmountO
    /// -> swimAmount (state on Entity, G9).
    pub fn get_swim_amount(&self, partial: f32) -> f32 {
        let e = &self.entity;
        e.swim_amount_o + (e.swim_amount - e.swim_amount_o) * partial
    }

    /// G11 OG tickDeath: deathTime++ while deadOrDying
    /// (LivingEntity.tick gate). Removal at 20 is
    /// LocalPlayer's (deathTime == 20 remove; server
    /// LivingEntity broadcasts entity event 60 =
    /// makePoofParticles at >= 20); the DeathScreen/
    /// respawn flow owns removal here, so counting
    /// continues and every render formula clamps
    /// duration at 20 (stated). H: returns true on the
    /// tick deathTime reaches exactly 20, the poof
    /// spawn tick.
    pub fn tick_death(&mut self) -> bool {
        if self.is_dead_or_dying() {
            self.death_time += 1;
            return self.death_time == 20;
        }
        false
    }

    /// H OG makePoofParticles spawn parameters (entity
    /// event 60): 20 particles, velocity gaussian*0.02
    /// per axis, position getRandomX(1)-xa*10 /
    /// getRandomY()-ya*10 / getRandomZ(1)-za*10 where
    /// getRandomX(spread) = x + bbWidth*(2*rand-1)*
    /// spread and getRandomY() = y + bbHeight*rand.
    /// Draw order per particle: xa, ya, za gaussians,
    /// then the three position doubles (OG argument
    /// evaluation order). Returns (position, velocity).
    pub fn make_poof_particles(&self, random: &mut dyn RandomSource) -> Vec<(Vec3, Vec3)> {
        let e = &self.entity;
        let mut out = Vec::with_capacity(20);
        for _ in 0..20 {
            let xa = random.next_gaussian() * 0.02;
            let ya = random.next_gaussian() * 0.02;
            let za = random.next_gaussian() * 0.02;
            let x = e.position.x + e.width as f64 * (2.0 * random.next_double() - 1.0) - xa * 10.0;
            let y = e.position.y + e.height as f64 * random.next_double() - ya * 10.0;
            let z = e.position.z + e.width as f64 * (2.0 * random.next_double() - 1.0) - za * 10.0;
            out.push((Vec3::new(x, y, z), Vec3::new(xa, ya, za)));
        }
        out
    }

    /// Per-tick timers: OG LivingEntity.tick hurtTime-- and
    /// ServerPlayer.tick damageCooldownTime--.
    pub fn tick_survival_timers(&mut self) {
        self.tick_death();
        self.tick_hurt_timers();
    }

    /// H hurtTime-- / damageCooldownTime-- only
    /// (LocalPlayer ticks death separately so the
    /// deathTime-20 poof queues exactly once).
    pub fn tick_hurt_timers(&mut self) {
        if self.hurt_time > 0 {
            self.hurt_time -= 1;
        }
        if self.damage_cooldown_time > 0 {
            self.damage_cooldown_time -= 1;
        }
    }

    /// OG travelInAir (no levitation/fluid/climbable in scope).
    pub fn travel_in_air(
        &mut self,
        world: &dyn CollisionWorld,
        input: Vec3,
        base_speed: f32,
        flying_speed: Option<f32>,
    ) {
        let pos_below = self.entity.block_pos_below();
        let block_friction = if self.entity.on_ground() {
            compute_modified_friction(
                world.block_friction(pos_below.0, pos_below.1, pos_below.2),
                attr::FRICTION_MODIFIER_DEFAULT as f32,
            )
        } else {
            1.0
        };
        // Player.travel (G5): while flying, vertical
        // movement is originalY * 0.6 after travel
        // (gravity discarded).
        let original_movement_y = self.entity.delta_movement.y;
        // handleRelativeFrictionAndCalculateMovement
        self.entity.move_relative(
            self.get_friction_influenced_speed(block_friction, base_speed, flying_speed),
            input,
        );
        let delta = self.entity.delta_movement;
        self.entity
            .move_entity(world, MoverType::Self_, delta, self.max_up_step());
        let movement = self.entity.delta_movement;
        let mut movement_y = movement.y;
        if flying_speed.is_some() && self.flying {
            // Player.travel flying branch.
            self.entity.delta_movement = Vec3::new(
                movement.x
                    * block_friction as f64
                    * compute_modified_friction(BASE_HORIZONTAL_AIR_DRAG, 1.0) as f64,
                original_movement_y * 0.6,
                movement.z
                    * block_friction as f64
                    * compute_modified_friction(BASE_HORIZONTAL_AIR_DRAG, 1.0) as f64,
            );
            return;
        }
        if world.has_chunk_at(pos_below.0, pos_below.2) {
            movement_y -= attr::GRAVITY_DEFAULT;
        } else if self.entity.get_y() > world.min_y() as f64 {
            movement_y = -0.1;
        } else {
            movement_y = 0.0;
        }
        let air_drag = compute_modified_friction(BASE_HORIZONTAL_AIR_DRAG, 1.0);
        let friction = block_friction * air_drag;
        let vertical_friction = compute_modified_friction(BASE_VERTICAL_AIR_DRAG, 1.0);
        self.entity.delta_movement = Vec3::new(
            movement.x * friction as f64,
            movement_y * vertical_friction as f64,
            movement.z * friction as f64,
        );
    }
    /// OG jumpInLiquid / goDownInWater.
    pub fn jump_in_liquid(&mut self) {
        self.entity.delta_movement.y += 0.04;
    }
    pub fn go_down_in_water(&mut self) {
        self.entity.delta_movement.y -= 0.04;
    }

    /// OG getFluidFallingAdjustedMovement (gravity 0.08).
    pub fn get_fluid_falling_adjusted_movement(&self, movement: Vec3) -> Vec3 {
        let gravity = attr::GRAVITY_DEFAULT;
        if gravity != 0.0 && !self.sprinting {
            let y = movement.y;
            let falling = y <= 0.0;
            let yd = if falling && (y - 0.005).abs() >= 0.003 && (y - gravity / 16.0).abs() < 0.003
            {
                -0.003
            } else {
                y - gravity / 16.0
            };
            Vec3::new(movement.x, yd, movement.z)
        } else {
            movement
        }
    }

    /// OG travelInWater (waterWalker/dolphins-grace
    /// deferred: attributes default 0, no effects).
    pub fn travel_in_water(&mut self, world: &dyn CollisionWorld, input: Vec3) {
        let old_y = self.entity.position.y;
        let slow_down: f32 = if self.sprinting { 0.9 } else { 0.8 };
        self.entity.move_relative(0.02, input);
        let delta = self.entity.delta_movement;
        self.entity
            .move_entity(world, MoverType::Self_, delta, self.max_up_step());
        let movement = self.entity.delta_movement;
        let mut movement = Vec3::new(
            movement.x * slow_down as f64,
            movement.y * 0.8,
            movement.z * slow_down as f64,
        );
        movement = self.get_fluid_falling_adjusted_movement(movement);
        self.entity.delta_movement = movement;
        // jumpOutOfFluid: jumping/swimming + horizontal
        // collision + free above -> y = 0.3.
        if (self.jumping || self.entity.swimming) && self.entity.horizontal_collision {
            let probe = Vec3::new(
                movement.x,
                movement.y + 0.6 - self.entity.position.y + old_y,
                movement.z,
            );
            if self.is_free(world, probe) {
                self.entity.delta_movement.y = 0.3;
            }
        }
    }

    /// OG travelInLava (G10): deep enough to swim
    /// (lava height > fluid jump threshold 0.4) scales
    /// the whole delta by lava drag 0.5; shallow
    /// multiplies (0.5, 0.8, 0.5) then applies the fluid
    /// falling adjustment. Either way gravity/4 is
    /// subtracted after (baseGravity 0.08 -> -0.02), then
    /// jumpOutOfFluid. No sprint slowDown branch (that
    /// is water-only) and no swim pose in lava.
    pub fn travel_in_lava(&mut self, world: &dyn CollisionWorld, input: Vec3) {
        let old_y = self.entity.position.y;
        self.entity.move_relative(0.02, input);
        let delta = self.entity.delta_movement;
        self.entity
            .move_entity(world, MoverType::Self_, delta, self.max_up_step());
        let movement = self.entity.delta_movement;
        if self.entity.lava_height > self.entity.get_fluid_jump_threshold() {
            self.entity.delta_movement = movement.scale(0.5);
        } else {
            let movement = Vec3::new(movement.x * 0.5, movement.y * 0.8, movement.z * 0.5);
            self.entity.delta_movement = self.get_fluid_falling_adjusted_movement(movement);
        }
        // baseGravity != 0: addDeltaMovement(0, -g/4, 0).
        self.entity.delta_movement.y -= attr::GRAVITY_DEFAULT / 4.0;
        if (self.jumping || self.entity.swimming) && self.entity.horizontal_collision {
            let movement = self.entity.delta_movement;
            let probe = Vec3::new(
                movement.x,
                movement.y + 0.6 - self.entity.position.y + old_y,
                movement.z,
            );
            if self.is_free(world, probe) {
                self.entity.delta_movement.y = 0.3;
            }
        }
    }

    /// OG Entity.isFree(movement): no collision for the
    /// bounding box moved by the vector (starter full-cube
    /// colliders).
    fn is_free(&self, world: &dyn CollisionWorld, movement: Vec3) -> bool {
        let bb = self
            .entity
            .get_bounding_box()
            .move_xyz(movement.x, movement.y, movement.z);
        super::entity::collect_colliders(world, bb).is_empty()
    }

    /// OG aiStep movement subset: noJumpDelay--, tiny-movement
    /// zeroing (player horizontal < 9e-6, |y| < 0.003), jump
    /// handling, travel. applyInput is LocalPlayer's.
    pub fn ai_step(
        &mut self,
        world: &dyn CollisionWorld,
        base_speed: f32,
        is_player: bool,
        flying_speed: Option<f32>,
    ) {
        if self.no_jump_delay > 0 {
            self.no_jump_delay -= 1;
        }
        let movement = self.entity.delta_movement;
        let (mut dx, mut dy, mut dz) = (movement.x, movement.y, movement.z);
        if is_player {
            if movement.horizontal_distance_sqr() < 9.0e-6 {
                dx = 0.0;
                dz = 0.0;
            }
        } else {
            if movement.x.abs() < 0.003 {
                dx = 0.0;
            }
            if movement.z.abs() < 0.003 {
                dz = 0.0;
            }
        }
        if movement.y.abs() < 0.003 {
            dy = 0.0;
        }
        self.entity.delta_movement = Vec3::new(dx, dy, dz);
        if self.jumping && !self.flying {
            // OG: fluidsToJumpIn(onGround ? threshold : 0)
            // non-empty -> jumpInLiquid, else ground jump.
            let threshold = if self.entity.on_ground() {
                self.entity.get_fluid_jump_threshold()
            } else {
                0.0
            };
            if (self.entity.in_water && self.entity.fluid_height > threshold)
                || (self.entity.in_lava && self.entity.lava_height > threshold)
            {
                self.jump_in_liquid();
            } else if self.entity.on_ground() && self.no_jump_delay == 0 {
                self.jump_from_ground();
                self.no_jump_delay = 10;
            }
        } else {
            self.no_jump_delay = 0;
        }
        let input = Vec3::new(self.xxa as f64, self.yya as f64, self.zza as f64);
        if self.entity.in_water && !self.flying {
            // Player.travel swim look-Y adjustment.
            if self.entity.swimming {
                let look_y = crate::net::minecraft::world::entity::player::player::get_look_angle(
                    self.entity.y_rot,
                    self.entity.x_rot,
                )
                .y;
                let multiplier = if look_y < -0.2 { 0.085 } else { 0.06 };
                let above = world.fluid_state(
                    self.entity.position.x.floor() as i32,
                    (self.entity.position.y + 0.9).floor() as i32,
                    self.entity.position.z.floor() as i32,
                );
                if look_y <= 0.0 || self.jumping || !above.is_empty() {
                    self.entity.delta_movement.y +=
                        (look_y - self.entity.delta_movement.y) * multiplier;
                }
            }
            self.travel_in_water(world, input);
        } else if self.entity.in_lava && !self.flying {
            // OG travelInFluid: not in water -> travelInLava.
            self.travel_in_lava(world, input);
        } else {
            self.travel_in_air(world, input, base_speed, flying_speed);
        }
    }
    /// G7 OG swing(hand, SwingAnimation.DEFAULT): WHACK
    /// duration 6, cannot restart while ticks in 1..=3.
    pub fn swing(&mut self, left_hand: bool) -> bool {
        if self.swinging && self.swing_ticks <= 3 && self.swing_ticks > 0 {
            return false;
        }
        if !self.swinging || self.swing_left_hand != left_hand {
            self.swing_animation_old = 0.0;
            self.swing_animation = 0.0;
        }
        self.swinging = true;
        self.swing_left_hand = left_hand;
        self.swing_ticks = 0;
        true
    }
    pub fn is_swinging(&self) -> bool {
        self.swinging
    }
    /// OG SwingState.getAnimation(partial).
    pub fn get_swing_animation(&self, partial: f32) -> f32 {
        if self.swing_animation >= self.swing_animation_old {
            self.swing_animation_old + (self.swing_animation - self.swing_animation_old) * partial
        } else {
            self.swing_animation_old
                + (self.swing_animation + 1.0 - self.swing_animation_old) * partial
        }
    }
    fn tick_swing(&mut self) {
        self.swing_animation_old = self.swing_animation;
        if self.swinging {
            self.swing_animation = (self.swing_ticks as f32 / 6.0).min(1.0);
            self.swing_ticks += 1;
            if self.swing_ticks > 7 {
                // OG: if (ticks++ > duration) clear; ticks
                // was duration+1 on the clearing tick.
                self.swinging = false;
                self.swing_animation = 0.0;
            }
        } else {
            self.swing_animation = 0.0;
        }
    }
    /// G7 per-tick animation update, called by LocalPlayer
    /// after movement with the tick-start position:
    /// swing tick, walk animation (distance*4 capped 1,
    /// factor 0.4), body/head turn (walk direction,
    /// swing forces facing, 0.3 lerp, 50 degree clamp).
    pub fn tick_animation(&mut self, start: Vec3) {
        self.tick_swing();
        self.attack_strength_ticker += 1;
        self.item_swap_ticker += 1;
        self.y_body_rot_o = self.y_body_rot;
        self.y_head_rot_o = self.y_head_rot;
        self.y_head_rot = self.entity.y_rot;
        let dx = self.entity.position.x - start.x;
        let dz = self.entity.position.z - start.z;
        let distance = (dx * dx + dz * dz).sqrt() as f32;
        if !self.is_dead_or_dying() {
            let target = (distance * 4.0).min(1.0);
            self.walk_animation.update(target, 0.4, 1.0);
        } else {
            self.walk_animation.stop();
        }
        let side_dist = (dx * dx + dz * dz) as f32;
        let mut y_body_rot_t = self.y_body_rot;
        if side_dist > 0.0025000002 {
            let walk_direction = (dz.atan2(dx) * (180.0 / std::f64::consts::PI) - 90.0) as f32;
            let diff = wrap_degrees(self.entity.y_rot - walk_direction).abs();
            if diff > 95.0 && diff < 265.0 {
                y_body_rot_t = walk_direction - 180.0;
            } else {
                y_body_rot_t = walk_direction;
            }
        }
        if self.swing_animation > 0.0 {
            y_body_rot_t = self.entity.y_rot;
        }
        // tickHeadTurn
        let delta = wrap_degrees(y_body_rot_t - self.y_body_rot);
        self.y_body_rot += delta * 0.3;
        let head_diff = wrap_degrees(self.entity.y_rot - self.y_body_rot);
        if head_diff.abs() > 50.0 {
            self.y_body_rot += head_diff - head_diff.signum() * 50.0;
        }
        // Keep old values within 180 of current (OG range checks).
        while self.y_body_rot - self.y_body_rot_o < -180.0 {
            self.y_body_rot_o -= 360.0;
        }
        while self.y_body_rot - self.y_body_rot_o >= 180.0 {
            self.y_body_rot_o += 360.0;
        }
        while self.y_head_rot - self.y_head_rot_o < -180.0 {
            self.y_head_rot_o -= 360.0;
        }
        while self.y_head_rot - self.y_head_rot_o >= 180.0 {
            self.y_head_rot_o += 360.0;
        }
    }
    pub fn reset_attack_strength_ticker(&mut self) {
        self.attack_strength_ticker = 0;
        self.item_swap_ticker = 0;
    }
    /// Player.getItemSwapScale: clamp((ticker+partial)/
    /// attack delay, 0, 1); starter delay 20 (attack
    /// speed 4 -> 20/4=5? see LocalPlayer caller: OG
    /// getCurrentItemAttackStrengthDelay = 20/attackSpeed,
    /// starter attack speed 4.0 gives 5).
    pub fn get_item_swap_scale(&self, partial: f32, delay: f32) -> f32 {
        ((self.item_swap_ticker as f32 + partial) / delay).clamp(0.0, 1.0)
    }
}

/// Mth.wrapDegrees subset.
pub fn wrap_degrees(mut degrees: f32) -> f32 {
    degrees %= 360.0;
    if degrees >= 180.0 {
        degrees -= 360.0;
    }
    if degrees < -180.0 {
        degrees += 360.0;
    }
    degrees
}

/// OG computeModifiedFriction: clamp(1-(1-f)*modifier, 0, 1).
pub fn compute_modified_friction(friction: f32, modifier: f32) -> f32 {
    (1.0 - (1.0 - friction) * modifier).clamp(0.0, 1.0)
}
