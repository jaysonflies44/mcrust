//! H damage+death tests: CombatRules armor/magic
//! fixtures, hurtTime/damageCooldown/invulnerableTime
//! windows, knockback strength/direction/resistance,
//! hurtDir, environmental amounts+intervals (fall /
//! lava / fire / starve), armor bypass by damage type,
//! death drop scatter, XP orb award/pickup/follow,
//! death poof (ExplodeParticle) spawn + engine gate,
//! vignette brightness/colour. Transcription-derived
//! from decompiled OG 26.4.1 + JAR tag data
//! (research/decompiled/h_damage, local only), not a
//! Java oracle; device unverified.

use std::collections::HashSet;

use mcrust::net::minecraft::client::gui::hud::Hud;
use mcrust::net::minecraft::client::particle::explode_particle::{ExplodeParticle, POOF_SPRITES};
use mcrust::net::minecraft::client::particle::particle_engine::{ParticleEngine, ParticleEvent};
use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::server::level::particle_status::ParticleStatus;
use mcrust::net::minecraft::world::damagesource::combat_rules;
use mcrust::net::minecraft::world::difficulty::Difficulty;
use mcrust::net::minecraft::world::entity::entity::CollisionWorld;
use mcrust::net::minecraft::world::entity::experience_orb::{
    get_experience_value, icon_for_value, ExperienceOrb,
};
use mcrust::net::minecraft::world::entity::player::player;
use mcrust::net::minecraft::world::food::food_data::FoodData;
use mcrust::net::minecraft::world::item::{item_stack::ItemStack, items};
use mcrust::net::minecraft::world::level::material::lava_fluid;
use mcrust::net::minecraft::world::phys::vec3::Vec3;

#[derive(Default)]
struct FakeWorld {
    solid: HashSet<(i32, i32, i32)>,
}
impl FakeWorld {
    fn floor(y: i32) -> Self {
        let mut solid = HashSet::new();
        for x in -10..=10 {
            for z in -10..=10 {
                solid.insert((x, y, z));
            }
        }
        Self { solid }
    }
}
impl CollisionWorld for FakeWorld {
    fn is_solid(&self, x: i32, y: i32, z: i32) -> bool {
        self.solid.contains(&(x, y, z))
    }
    fn block_friction(&self, _x: i32, _y: i32, _z: i32) -> f32 {
        0.6
    }
}

fn player_at(y: f64) -> LocalPlayer {
    LocalPlayer::new(Vec3::new(0.5, y, 0.5))
}

fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
}

#[test]
fn combat_rules_armor_formula_fixtures() {
    // toughness = 2 + tough/4; real = clamp(armor -
    // dmg/toughness, armor*0.2, 20); dmg *= 1 - real/25.
    // Full diamond-ish armor 20, toughness 8, dmg 10:
    // toughness 4, real 17.5, fraction 0.7 -> 3.0.
    close(combat_rules::get_damage_after_absorb(10.0, 20.0, 8.0), 3.0);
    // Armor 20 toughness 0 dmg 10: real 15 -> 4.0.
    close(combat_rules::get_damage_after_absorb(10.0, 20.0, 0.0), 4.0);
    // Huge hit floors at armor*0.2 = 4: 100 * 0.84 = 84.
    close(
        combat_rules::get_damage_after_absorb(100.0, 20.0, 0.0),
        84.0,
    );
    // Armor 7 dmg 4: real 5, fraction 0.2 -> 3.2.
    close(combat_rules::get_damage_after_absorb(4.0, 7.0, 0.0), 3.2);
    // No armor: identity.
    close(combat_rules::get_damage_after_absorb(4.0, 0.0, 0.0), 4.0);
    // Armor above 20 clamps real armor at 20 (80% cap):
    // dmg 1, armor 30: real clamp(29.5, 6, 20) = 20.
    close(combat_rules::get_damage_after_absorb(1.0, 30.0, 0.0), 0.2);
}

#[test]
fn combat_rules_magic_absorb_fixtures() {
    close(combat_rules::get_damage_after_magic_absorb(10.0, 20.0), 2.0);
    // Protection points clamp at 20.
    close(combat_rules::get_damage_after_magic_absorb(10.0, 25.0), 2.0);
    close(combat_rules::get_damage_after_magic_absorb(10.0, 4.0), 8.4);
    close(combat_rules::get_damage_after_magic_absorb(10.0, 0.0), 10.0);
}

#[test]
fn iframes_hurt_time_cooldown_and_invulnerable_time() {
    let mut p = player_at(64.0);
    let first = p.hurt(5.0, player::DEATH_MESSAGE_GENERIC);
    assert!(first.took_full_damage);
    close(first.applied, 5.0);
    // hurtTime/hurtDuration 10, damageCooldownTime 20.
    assert_eq!(p.living.hurt_time, 10);
    assert_eq!(p.living.hurt_duration, 10);
    assert_eq!(p.living.damage_cooldown_time, 20);
    // Cooldown window > 10: equal/smaller rejected,
    // larger applies only the excess, no hurtTime reset.
    p.living.hurt_time = 3;
    close(p.hurt(5.0, player::DEATH_MESSAGE_GENERIC).applied, 0.0);
    close(p.hurt(3.0, player::DEATH_MESSAGE_GENERIC).applied, 0.0);
    let excess = p.hurt(8.0, player::DEATH_MESSAGE_GENERIC);
    close(excess.applied, 3.0);
    assert!(!excess.took_full_damage);
    assert_eq!(p.living.hurt_time, 3);
    close(p.living.get_health(), 20.0 - 5.0 - 3.0);
    // At cooldown 10 the window closes: full damage,
    // timers reset.
    p.living.damage_cooldown_time = 10;
    let full = p.hurt(4.0, player::DEATH_MESSAGE_GENERIC);
    assert!(full.took_full_damage);
    close(full.applied, 4.0);
    assert_eq!(p.living.hurt_time, 10);
    assert_eq!(p.living.damage_cooldown_time, 20);
    // invulnerableTime gate (Entity.isInvulnerableToBase):
    // blocks even bypass-cooldown-scale hits; OG hurt
    // itself never sets it.
    p.living.damage_cooldown_time = 0;
    p.living.entity.invulnerable_time = 20;
    close(p.hurt(4.0, player::DEATH_MESSAGE_GENERIC).applied, 0.0);
    p.living.entity.invulnerable_time = 0;
    close(p.hurt(4.0, player::DEATH_MESSAGE_GENERIC).applied, 4.0);
}

#[test]
fn knockback_strength_direction_and_hurt_dir() {
    // Attacker east of the player: knockback west
    // (-x) 0.4, up min(0.4, 0/2+0.4) on ground,
    // hurtDir = atan2(0, 2) - yRot = 0.
    let mut p = player_at(64.0);
    p.living.entity.on_ground = true;
    p.hurt_from(
        2.0,
        player::DEATH_MESSAGE_GENERIC,
        Vec3::new(2.5, 64.0, 0.5),
    );
    let d = p.living.entity.delta_movement;
    assert!((d.x + 0.4).abs() < 1e-9, "dx {d:?}");
    assert!((d.y - 0.4).abs() < 1e-9, "dy {d:?}");
    assert!(d.z.abs() < 1e-9, "dz {d:?}");
    close(p.living.get_hurt_dir(), 0.0);
    // Attacker north (-z): knockback +z, hurtDir -90.
    let mut p = player_at(64.0);
    p.living.entity.on_ground = true;
    p.hurt_from(
        2.0,
        player::DEATH_MESSAGE_GENERIC,
        Vec3::new(0.5, 64.0, -1.5),
    );
    let d = p.living.entity.delta_movement;
    assert!((d.z - 0.4).abs() < 1e-9, "dz {d:?}");
    close(p.living.get_hurt_dir(), -90.0);
    // Existing velocity halves horizontally.
    let mut p = player_at(64.0);
    p.living.entity.on_ground = true;
    p.living.entity.set_delta_movement(Vec3::new(0.2, 0.0, 0.0));
    p.hurt_from(
        2.0,
        player::DEATH_MESSAGE_GENERIC,
        Vec3::new(2.5, 64.0, 0.5),
    );
    assert!((p.living.entity.delta_movement.x - (0.1 - 0.4)).abs() < 1e-9);
    // Airborne: vertical velocity preserved.
    let mut p = player_at(64.0);
    p.living.entity.on_ground = false;
    p.living
        .entity
        .set_delta_movement(Vec3::new(0.0, -0.5, 0.0));
    p.hurt_from(
        2.0,
        player::DEATH_MESSAGE_GENERIC,
        Vec3::new(2.5, 64.0, 0.5),
    );
    assert!((p.living.entity.delta_movement.y + 0.5).abs() < 1e-9);
    // Knockback resistance 0.5 halves power (and lift).
    let mut p = player_at(64.0);
    p.living.entity.on_ground = true;
    p.living.knockback_resistance = 0.5;
    p.hurt_from(
        2.0,
        player::DEATH_MESSAGE_GENERIC,
        Vec3::new(2.5, 64.0, 0.5),
    );
    let d = p.living.entity.delta_movement;
    assert!(
        (d.x + 0.2).abs() < 1e-9 && (d.y - 0.2).abs() < 1e-9,
        "{d:?}"
    );
    // Resistance 1.0: no knockback at all.
    let mut p = player_at(64.0);
    p.living.entity.on_ground = true;
    p.living.knockback_resistance = 1.0;
    p.hurt_from(
        2.0,
        player::DEATH_MESSAGE_GENERIC,
        Vec3::new(2.5, 64.0, 0.5),
    );
    assert_eq!(p.living.entity.delta_movement, Vec3::ZERO);
    // Environmental sources are no_knockback: no motion.
    let mut p = player_at(64.0);
    p.living.entity.on_ground = true;
    p.hurt(4.0, player::DEATH_MESSAGE_LAVA);
    assert_eq!(p.living.entity.delta_movement, Vec3::ZERO);
    // Cooldown excess hit: no second knockback.
    let mut p = player_at(64.0);
    p.living.entity.on_ground = true;
    p.hurt_from(
        2.0,
        player::DEATH_MESSAGE_GENERIC,
        Vec3::new(2.5, 64.0, 0.5),
    );
    p.living.entity.set_delta_movement(Vec3::ZERO);
    p.hurt_from(
        5.0,
        player::DEATH_MESSAGE_GENERIC,
        Vec3::new(2.5, 64.0, 0.5),
    );
    assert_eq!(p.living.entity.delta_movement, Vec3::ZERO);
}

#[test]
fn armor_applies_to_lava_but_not_fall_drown_starve_fire() {
    // Armor 20 / toughness 0 vs lava 4.0: real armor
    // clamp(20-2, 4, 20) = 18, fraction 0.72 -> 1.12.
    let mut p = player_at(64.0);
    p.living.armor = 20.0;
    let out = p.hurt(lava_fluid::LAVA_HURT_DAMAGE, player::DEATH_MESSAGE_LAVA);
    close(out.applied, 4.0 * (1.0 - 18.0 / 25.0));
    // Fall/drown/starve/on_fire bypass armor (tag data).
    for key in [
        player::DEATH_MESSAGE_FALL,
        player::DEATH_MESSAGE_DROWN,
        player::DEATH_MESSAGE_STARVE,
        player::DEATH_MESSAGE_ON_FIRE,
    ] {
        let mut p = player_at(64.0);
        p.living.armor = 20.0;
        p.living.armor_toughness = 8.0;
        close(p.hurt(4.0, key).applied, 4.0);
    }
    // Attacker hit reduced by armor.
    let mut p = player_at(64.0);
    p.living.armor = 20.0;
    p.living.armor_toughness = 8.0;
    let out = p.hurt_from(
        10.0,
        player::DEATH_MESSAGE_GENERIC,
        Vec3::new(2.5, 64.0, 0.5),
    );
    close(out.applied, 3.0);
}

#[test]
fn environmental_amounts_and_intervals() {
    // Fall: floor(fall + 1e-6 - 3).
    let p = player_at(64.0);
    assert_eq!(p.living.calculate_fall_damage(3.0, 1.0), 0);
    assert_eq!(p.living.calculate_fall_damage(4.0, 1.0), 1);
    assert_eq!(p.living.calculate_fall_damage(10.5, 1.0), 7);
    assert_eq!(p.living.calculate_fall_damage(23.0, 1.0), 20);
    // Lava 4.0 per hurt, cooldown-gated repeats.
    close(lava_fluid::LAVA_HURT_DAMAGE, 4.0);
    // Fire: 1.0 when remainingFireTicks % 20 == 0.
    let world = FakeWorld::floor(63);
    let mut p = player_at(64.0);
    p.living.entity.remaining_fire_ticks = 300;
    p.tick(&world);
    close(p.living.get_health(), 19.0);
    assert_eq!(p.living.entity.remaining_fire_ticks, 299);
    // Starve: food 0, every 80 ticks 1.0 above the
    // difficulty floor (Normal: health > 1).
    let mut food = FoodData::new();
    food.set_food_level(0);
    food.set_saturation(0.0);
    let mut starve_at = Vec::new();
    for tick in 1..=240 {
        let out = food.tick(Difficulty::Normal, true, false, 20.0);
        if out.starve_damage > 0.0 {
            close(out.starve_damage, 1.0);
            starve_at.push(tick);
        }
    }
    assert_eq!(starve_at, vec![80, 160, 240]);
    // Easy never starves below 10 health.
    let mut food = FoodData::new();
    food.set_food_level(0);
    food.set_saturation(0.0);
    let mut any = false;
    for _ in 0..200 {
        any |= food.tick(Difficulty::Easy, true, false, 10.0).starve_damage > 0.0;
    }
    assert!(!any);
}

#[test]
fn death_drops_scatter_and_xp_orbs() {
    let mut p = player_at(64.0);
    p.inventory.set_item(0, ItemStack::new(items::DIRT, 64));
    p.inventory.set_item(5, ItemStack::new(items::STONE, 3));
    p.inventory.set_item(39, ItemStack::new(items::OAK_LOG, 1)); // equipment
    p.experience_level = 10; // reward min(70, 100) = 70
    let out = p.hurt(100.0, player::DEATH_MESSAGE_GENERIC);
    assert!(out.died);
    // Inventory emptied by dropAll.
    assert!(p.inventory.is_empty());
    let drops = p.take_pending_death_drops();
    assert_eq!(drops.len(), 3);
    for drop in &drops {
        // createItemStackToDrop(randomly=true):
        // pickupDelay 40, vy 0.2, horizontal <= 0.5,
        // spawn at eyeY - 0.3.
        assert_eq!(drop.pickup_delay, 40);
        assert!((drop.delta_movement.y - 0.2).abs() < 1e-9);
        let horiz = (drop.delta_movement.x.powi(2) + drop.delta_movement.z.powi(2)).sqrt();
        assert!(horiz <= 0.5 + 1e-9, "horiz {horiz}");
        assert!((drop.position.y - (64.0 + 1.62 - 0.3)).abs() < 1e-6);
    }
    // XP 70 splits 37 + 17 + 7 + 7 + 1 + 1 (ladder).
    let orbs = p.take_pending_experience_orbs();
    let values: Vec<i32> = orbs.iter().map(|o| o.get_value()).collect();
    assert_eq!(values, vec![37, 17, 7, 7, 1, 1]);
    assert_eq!(values.iter().sum::<i32>(), 70);
    // Player.die delta: hurtDir 0, yRot 0 ->
    // (-cos0*0.1, 0.1, -sin0*0.1).
    let d = p.living.entity.delta_movement;
    assert!((d.x + 0.1).abs() < 1e-6 && (d.y - 0.1).abs() < 1e-9 && d.z.abs() < 1e-6);
    // keepInventory: no drops, no XP.
    let mut p = player_at(64.0);
    p.keep_inventory = true;
    p.inventory.set_item(0, ItemStack::new(items::DIRT, 64));
    p.experience_level = 10;
    p.hurt(100.0, player::DEATH_MESSAGE_GENERIC);
    assert!(!p.inventory.is_empty());
    assert!(p.pending_death_drops.is_empty());
    assert!(p.pending_experience_orbs.is_empty());
    // Reward cap: level 30 -> min(210, 100) = 100.
    let mut p = player_at(64.0);
    p.experience_level = 30;
    p.hurt(100.0, player::DEATH_MESSAGE_GENERIC);
    let total: i32 = p
        .pending_experience_orbs
        .iter()
        .map(|o| o.get_value())
        .sum();
    assert_eq!(total, 100);
}

#[test]
fn death_poof_at_death_time_20_once() {
    let mut p = player_at(64.0);
    p.hurt(100.0, player::DEATH_MESSAGE_GENERIC);
    let _ = p.take_particle_events();
    for tick in 1..20 {
        assert!(!p.tick_death(), "tick {tick}");
        assert!(p.particle_events.is_empty());
    }
    assert!(p.tick_death());
    assert_eq!(p.living.death_time, 20);
    let events = p.take_particle_events();
    assert_eq!(events.len(), 1);
    let ParticleEvent::Poof { spawns } = events[0] else {
        panic!("expected Poof event");
    };
    // makePoofParticles: 20 spawns, velocity
    // gaussian*0.02 (small), positions near the body.
    for (pos, vel) in spawns {
        assert!(vel.x.abs() < 0.2 && vel.y.abs() < 0.2 && vel.z.abs() < 0.2);
        assert!((pos.x - 0.5).abs() < 2.0 && (pos.z - 0.5).abs() < 2.0);
        assert!(pos.y > 62.0 && pos.y < 67.0);
    }
    // No second burst.
    assert!(!p.tick_death());
    assert!(p.particle_events.is_empty());
    // Engine gate: All spawns 20, Minimal spawns 0.
    let mut engine = ParticleEngine::with_seed(7);
    let spawned =
        engine.add_poof_particles(ParticleStatus::All, Vec3::new(0.5, 65.62, 0.5), &spawns);
    assert_eq!(spawned, 20);
    engine.tick(&|_, _, _| false);
    assert_eq!(engine.explode_particles().len(), 20);
    let mut engine = ParticleEngine::with_seed(7);
    assert_eq!(
        engine.add_poof_particles(ParticleStatus::Minimal, Vec3::new(0.5, 65.62, 0.5), &spawns,),
        0
    );
    // >32 blocks from camera: dropped.
    let mut engine = ParticleEngine::with_seed(7);
    assert_eq!(
        engine.add_poof_particles(ParticleStatus::All, Vec3::new(100.5, 65.62, 0.5), &spawns,),
        0
    );
}

#[test]
fn explode_particle_exact_fields() {
    let mut engine = ParticleEngine::with_seed(42);
    let spawns = [(Vec3::new(0.5, 65.0, 0.5), Vec3::new(0.01, 0.02, 0.03))];
    engine.add_poof_particles(ParticleStatus::All, Vec3::new(0.5, 65.62, 0.5), &spawns);
    engine.tick(&|_, _, _| false);
    let particle = &engine.explode_particles()[0];
    let p = &particle.quad.particle;
    // gravity -0.1, friction 0.9, lifetime
    // (int)(16/(rand*0.8+0.2))+2 in 18..=82.
    close(p.gravity, -0.1);
    close(p.friction, 0.9);
    assert!((18..=82).contains(&p.lifetime), "lifetime {}", p.lifetime);
    // Velocity = aux + (rand*2-1)*0.05 per axis.
    assert!((p.xd - 0.01).abs() <= 0.05);
    assert!((p.yd - 0.02).abs() <= 0.05);
    assert!((p.zd - 0.03).abs() <= 0.05);
    // Grey colour 0.7..1.0, quadSize 0.1..0.7.
    assert!((0.7..=1.0).contains(&particle.quad.r_col));
    assert_eq!(particle.quad.r_col, particle.quad.g_col);
    assert_eq!(particle.quad.g_col, particle.quad.b_col);
    assert!((0.1..=0.7).contains(&particle.quad.quad_size));
    // Sprite from age: index age*7/lifetime over
    // generic_7..generic_0.
    assert_eq!(POOF_SPRITES[0], "particle/generic_7");
    assert_eq!(POOF_SPRITES[7], "particle/generic_0");
    assert_eq!(particle.sprite(), POOF_SPRITES[0]); // age 0 after spawn tick
                                                    // Direct ctor determinism bounds over many seeds.
    for seed in 0..50 {
        let mut rng =
            mcrust::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource::new(seed);
        let particle = ExplodeParticle::new(&mut rng, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        assert!((18..=82).contains(&particle.quad.particle.lifetime));
    }
}

#[test]
fn experience_orb_award_icon_pickup_follow() {
    // Ladder fixtures.
    assert_eq!(get_experience_value(1), 1);
    assert_eq!(get_experience_value(2), 1);
    assert_eq!(get_experience_value(3), 3);
    assert_eq!(get_experience_value(100), 73);
    assert_eq!(get_experience_value(3000), 2477);
    assert_eq!(icon_for_value(1), 0);
    assert_eq!(icon_for_value(3), 1);
    assert_eq!(icon_for_value(73), 5);
    assert_eq!(icon_for_value(2477), 10);
    // Pickup: takeXpDelay gate sets 2, count--.
    let mut rng =
        mcrust::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource::new(3);
    let mut orb = ExperienceOrb::new(Vec3::new(0.5, 64.0, 0.5), 7, &mut rng);
    orb.count = 2;
    let mut delay = 0;
    assert_eq!(orb.player_touch(&mut delay), Some(7));
    assert_eq!(delay, 2);
    assert_eq!(orb.count, 1);
    assert!(!orb.removed);
    // Delay blocks the next pickup.
    assert_eq!(orb.player_touch(&mut delay), None);
    delay = 0;
    assert_eq!(orb.player_touch(&mut delay), Some(7));
    assert!(orb.removed);
    // Follow magnet: player 4 blocks east, eye 1.62;
    // power = 1 - dist/8, accel = normalize*power^2*0.1
    // toward (x, y+0.81, z) before gravity/drag.
    let world = FakeWorld::floor(63);
    let mut orb = ExperienceOrb::new(Vec3::new(0.5, 64.0, 0.5), 1, &mut rng);
    orb.delta_movement = Vec3::ZERO;
    orb.tick(
        &world,
        Some((Vec3::new(4.5, 64.0, 0.5), 1.62, false, false)),
    );
    assert!(orb.delta_movement.x > 0.0, "{:?}", orb.delta_movement);
    // Beyond 8 blocks: no magnet (only gravity+drag).
    let mut orb = ExperienceOrb::new(Vec3::new(0.5, 64.0, 0.5), 1, &mut rng);
    orb.delta_movement = Vec3::ZERO;
    orb.tick(
        &world,
        Some((Vec3::new(20.5, 64.0, 0.5), 1.62, false, false)),
    );
    assert_eq!(orb.delta_movement.x, 0.0);
    // Merge predicate: same value, id diff % 40 == 0.
    let mut a = ExperienceOrb::new(Vec3::ZERO, 7, &mut rng);
    let mut b = ExperienceOrb::new(Vec3::ZERO, 7, &mut rng);
    a.id = 1;
    b.id = 41;
    assert!(a.can_merge(&b));
    b.id = 42;
    assert!(!a.can_merge(&b));
    b.id = 41;
    b.count = 3;
    a.merge(&mut b);
    assert_eq!(a.count, 4);
    assert!(b.removed);
}

#[test]
fn vignette_brightness_and_color() {
    let mut hud = Hud::new();
    close(hud.vignette_brightness, 1.0);
    // Dark cave: levelBrightness 0 -> target 1, stays.
    hud.update_vignette_brightness(0.0);
    close(hud.vignette_brightness, 1.0);
    // Bright: target 0, lerp 0.01 per frame.
    hud.update_vignette_brightness(1.0);
    close(hud.vignette_brightness, 0.99);
    for _ in 0..99 {
        hud.update_vignette_brightness(1.0);
    }
    assert!(hud.vignette_brightness < 0.37 && hud.vignette_brightness > 0.36);
    // Colour: grey without border warning.
    hud.vignette_brightness = 0.5;
    assert_eq!(hud.vignette_color(0.0), [0.5, 0.5, 0.5, 1.0]);
    // Border warning 1.0: red 0, greenBlue 1.
    assert_eq!(hud.vignette_color(1.0), [0.0, 1.0, 1.0, 1.0]);
    // Border warning 0.5 at brightness 0.5:
    // red 0.25, greenBlue 0.75.
    assert_eq!(hud.vignette_color(0.5), [0.25, 0.75, 0.75, 1.0]);
}
