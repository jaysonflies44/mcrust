//! G3 survival + HUD tests: fall damage amounts, damage
//! cooldown window, FoodData regen/starve/exhaustion
//! timing fixtures, peaceful regeneration, XP thresholds
//! and level loops, death -> DeathScreen -> respawn flow
//! (keepInventory false clear), HUD layout math + heart/
//! food/armor/air icon selection, XP bar/level geometry,
//! creative HUD hiding, player NBT round-trip.
//! Transcription-derived from decompiled OG 26.4.1 + JAR
//! (tools/evidence_g3.py), not a Java oracle; device
//! unverified.

use std::collections::HashSet;

use mcrust::net::minecraft::client::gui::contextualbar::{contextual_bar, experience_bar};
use mcrust::net::minecraft::client::gui::hud::{self, Hud, PlayerHealthState};
use mcrust::net::minecraft::client::gui::screens::death_screen;
use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::world::difficulty::Difficulty;
use mcrust::net::minecraft::world::entity::entity::CollisionWorld;
use mcrust::net::minecraft::world::entity::player::player;
use mcrust::net::minecraft::world::food::food_data::FoodData;
use mcrust::net::minecraft::world::item::item_stack::ItemStack;
use mcrust::net::minecraft::world::level::game_type::GameType;
use mcrust::net::minecraft::world::phys::vec3::Vec3;
use mcrust::platform::menu::{AppScreen, MenuState, PendingAction};
use mcrust::platform::save::PlayerSave;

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

#[test]
fn fall_damage_amounts_og_formula() {
    // calculateFallDamage = floor(fall + 1e-6 - 3.0):
    // <=3 blocks safe, then 1 per extra block.
    let p = player_at(64.0);
    for (fall, dmg) in [
        (0.0, -3),
        (2.9, -1),
        (3.0, 0),
        (3.5, 0),
        (4.0, 1),
        (5.0, 2),
        (10.0, 7),
        (23.0, 20),
        (24.0, 21),
    ] {
        assert_eq!(
            p.living.calculate_fall_damage(fall, 1.0),
            dmg,
            "fall {fall}"
        );
    }
    // Real drop: 10 blocks onto floor deals 7.
    let world = FakeWorld::floor(63);
    let mut p = player_at(74.0);
    for _ in 0..20 {
        p.tick(&world);
    }
    assert!((p.entity().position.y - 64.0).abs() < 1e-9);
    assert_eq!(p.living.get_health(), 13.0);
    assert_eq!(p.death_message_key, None);
    // 3-block drop is safe.
    let mut p = player_at(67.0);
    for _ in 0..60 {
        p.tick(&world);
    }
    assert_eq!(p.living.get_health(), 20.0);
    // Lethal fall: death flag + fell message.
    let mut p = player_at(90.0);
    for _ in 0..100 {
        p.tick(&world);
        if p.living.is_dead_or_dying() {
            break;
        }
    }
    assert!(p.living.is_dead_or_dying());
    assert_eq!(p.living.get_health(), 0.0);
    assert_eq!(p.death_message_key, Some(player::DEATH_MESSAGE_FALL));
}

#[test]
fn damage_cooldown_window_og() {
    let mut p = player_at(64.0);
    let first = p.hurt(5.0, player::DEATH_MESSAGE_GENERIC);
    assert_eq!(first.applied, 5.0);
    assert!(first.took_full_damage);
    assert_eq!(p.living.get_health(), 15.0);
    assert_eq!(p.living.hurt_time, 10);
    assert_eq!(p.living.damage_cooldown_time, 20);
    // Inside window (>10): smaller/equal hit rejected,
    // larger hit applies only the excess, no timer reset.
    assert_eq!(p.hurt(5.0, player::DEATH_MESSAGE_GENERIC).applied, 0.0);
    assert_eq!(p.hurt(3.0, player::DEATH_MESSAGE_GENERIC).applied, 0.0);
    let excess = p.hurt(8.0, player::DEATH_MESSAGE_GENERIC);
    assert_eq!(excess.applied, 3.0);
    assert!(!excess.took_full_damage);
    assert_eq!(p.living.get_health(), 12.0);
    assert_eq!(p.living.damage_cooldown_time, 20);
    // After cooldown drops to 10, full damage again.
    for _ in 0..10 {
        p.living.tick_survival_timers();
    }
    assert_eq!(p.living.damage_cooldown_time, 10);
    assert_eq!(p.hurt(4.0, player::DEATH_MESSAGE_GENERIC).applied, 4.0);
    assert_eq!(p.living.get_health(), 8.0);
    // Invulnerable ability blocks entirely.
    p.abilities.invulnerable = true;
    assert_eq!(p.hurt(4.0, player::DEATH_MESSAGE_GENERIC).applied, 0.0);
    assert_eq!(p.living.get_health(), 8.0);
}

#[test]
fn food_exhaustion_drain_and_peaceful_gate() {
    let mut food = FoodData::new();
    assert_eq!(food.get_food_level(), 20);
    assert_eq!(food.get_saturation_level(), 5.0);
    // Exhaustion > 4 drains saturation first.
    food.add_exhaustion(4.0);
    food.tick(Difficulty::Normal, true, false, 20.0);
    assert_eq!(food.get_saturation_level(), 5.0, "not > 4 yet");
    food.add_exhaustion(0.1);
    food.tick(Difficulty::Normal, true, false, 20.0);
    assert_eq!(food.get_saturation_level(), 4.0);
    assert!((food.get_exhaustion_level() - 0.1).abs() < 1e-6);
    // Saturation empty: food drains except on Peaceful.
    food.set_saturation(0.0);
    food.add_exhaustion(10.0);
    food.tick(Difficulty::Peaceful, true, false, 20.0);
    assert_eq!(food.get_food_level(), 20, "peaceful never drains food");
    food.tick(Difficulty::Normal, true, false, 20.0);
    assert_eq!(food.get_food_level(), 19);
    // addExhaustion cap 40.
    food.add_exhaustion(100.0);
    assert_eq!(food.get_exhaustion_level(), 40.0);
    // eat clamps: food 20 cap, saturation <= food.
    let mut food = FoodData::new();
    food.set_food_level(18);
    food.set_saturation(0.0);
    food.eat(4, 0.6); // saturation 4*0.6*2 = 4.8
    assert_eq!(food.get_food_level(), 20);
    assert!((food.get_saturation_level() - 4.8).abs() < 1e-6);
    assert!(food.has_enough_food());
    food.set_food_level(6);
    assert!(!food.has_enough_food(), "sprint gate food > 6");
}

#[test]
fn natural_regen_fast_and_slow_timing() {
    // Fast path: food 20, saturation 5, hurt: heal every
    // 10 ticks by min(sat,6)/6, exhaustion += spent.
    let mut food = FoodData::new();
    let mut heals = Vec::new();
    for tick in 1..=10 {
        let out = food.tick(Difficulty::Normal, true, true, 10.0);
        if out.heal > 0.0 {
            heals.push((tick, out.heal));
        }
    }
    assert_eq!(heals.len(), 1);
    assert_eq!(heals[0].0, 10);
    assert!((heals[0].1 - 5.0 / 6.0).abs() < 1e-6);
    assert!((food.get_exhaustion_level() - 5.0).abs() < 1e-6);
    // Next tick drains exhaustion: saturation 5 -> 4.
    food.tick(Difficulty::Normal, true, true, 10.0);
    assert_eq!(food.get_saturation_level(), 4.0);
    // Slow path: food 18, saturation 0: heal 1 at tick 80.
    let mut food = FoodData::new();
    food.set_food_level(18);
    food.set_saturation(0.0);
    let mut heal_tick = None;
    for tick in 1..=80 {
        let out = food.tick(Difficulty::Normal, true, true, 10.0);
        if out.heal > 0.0 {
            heal_tick = Some((tick, out.heal));
        }
    }
    assert_eq!(heal_tick, Some((80, 1.0)));
    assert_eq!(food.get_exhaustion_level(), 6.0);
    // Food 17: no regen, timer resets.
    let mut food = FoodData::new();
    food.set_food_level(17);
    food.set_saturation(0.0);
    for _ in 0..100 {
        assert_eq!(food.tick(Difficulty::Normal, true, true, 10.0).heal, 0.0);
    }
    // Full health (canHealNaturally false): no fast path.
    let mut food = FoodData::new();
    for _ in 0..20 {
        assert_eq!(food.tick(Difficulty::Normal, true, false, 20.0).heal, 0.0);
    }
    assert_eq!(food.get_tick_timer(), 0);
}

#[test]
fn starvation_difficulty_floors() {
    // food 0, every 80 ticks: hurt 1 only above floor.
    let cases = [
        (Difficulty::Peaceful, 20.0, 1.0), // OG: health > 10 branch has no peaceful exemption
        (Difficulty::Easy, 20.0, 1.0),     // health > 10 always
        (Difficulty::Easy, 10.0, 0.0),
        (Difficulty::Normal, 10.0, 1.0),
        (Difficulty::Normal, 1.0, 0.0),
        (Difficulty::Hard, 1.0, 1.0),
        (Difficulty::Hard, 0.5, 1.0),
    ];
    for (difficulty, health, expected) in cases {
        let mut food = FoodData::new();
        food.set_food_level(0);
        food.set_saturation(0.0);
        let mut damage = 0.0;
        for tick in 1..=80 {
            let out = food.tick(difficulty, true, false, health);
            if out.starve_damage > 0.0 {
                assert_eq!(tick, 80);
                damage = out.starve_damage;
            }
        }
        assert_eq!(damage, expected, "{difficulty:?} health {health}");
    }
    // End-to-end: hard starvation kills with starve message.
    let world = FakeWorld::floor(63);
    let mut p = player_at(64.0);
    p.living.set_health(1.0);
    p.food_data.set_food_level(0);
    p.food_data.set_saturation(0.0);
    for _ in 0..90 {
        p.tick_with_difficulty(&world, Difficulty::Hard);
        if p.living.is_dead_or_dying() {
            break;
        }
    }
    assert!(p.living.is_dead_or_dying());
    assert_eq!(p.death_message_key, Some(player::DEATH_MESSAGE_STARVE));
}

#[test]
fn peaceful_regeneration_og() {
    let world = FakeWorld::floor(63);
    let mut p = player_at(64.0);
    p.living.set_health(10.0);
    p.food_data.set_food_level(10);
    p.food_data.set_saturation(0.0);
    // tickCount % 20 == 0 heal+sat, % 10 == 0 food+1.
    for _ in 0..20 {
        p.tick_with_difficulty(&world, Difficulty::Peaceful);
    }
    assert_eq!(p.living.get_health(), 11.0);
    assert_eq!(p.food_data.get_saturation_level(), 1.0);
    assert_eq!(p.food_data.get_food_level(), 12);
    // Normal difficulty: no peaceful regen (food 12 < 18).
    let mut p = player_at(64.0);
    p.living.set_health(10.0);
    p.food_data.set_food_level(12);
    p.food_data.set_saturation(0.0);
    for _ in 0..40 {
        p.tick_with_difficulty(&world, Difficulty::Normal);
    }
    assert_eq!(p.living.get_health(), 10.0);
}

#[test]
fn exhaustion_sources_jump_sprint() {
    let world = FakeWorld::floor(63);
    // Jump: 0.05 exhaustion.
    let mut p = player_at(64.0);
    for _ in 0..5 {
        p.tick(&world);
    }
    let before = p.food_data.get_exhaustion_level();
    p.input.key_presses.jump = true;
    p.tick(&world);
    p.input.key_presses.jump = false;
    assert!(
        (p.food_data.get_exhaustion_level() - before - 0.05).abs() < 1e-6,
        "jump exhaustion {}",
        p.food_data.get_exhaustion_level() - before
    );
    // Sprint jump: 0.2 + sprint movement charge.
    let mut p = player_at(64.0);
    for _ in 0..5 {
        p.tick(&world);
    }
    p.input.move_vector = mcrust::net::minecraft::world::phys::vec2::Vec2::new(0.0, 1.0);
    p.input.key_presses.forward = true;
    p.input.key_presses.sprint = true;
    for _ in 0..10 {
        p.tick(&world);
    }
    assert!(p.living.is_sprinting());
    let sprint_exhaustion = p.food_data.get_exhaustion_level();
    assert!(sprint_exhaustion > 0.0, "sprint movement charges");
    // Sprint gate: food <= 6 cannot start sprinting.
    let mut p = player_at(64.0);
    p.food_data.set_food_level(6);
    for _ in 0..5 {
        p.tick(&world);
    }
    p.input.move_vector = mcrust::net::minecraft::world::phys::vec2::Vec2::new(0.0, 1.0);
    p.input.key_presses.forward = true;
    p.input.key_presses.sprint = true;
    for _ in 0..10 {
        p.tick(&world);
    }
    assert!(!p.living.is_sprinting(), "food 6 blocks sprint start");
}

#[test]
fn xp_thresholds_and_level_loops() {
    // getXpNeededForNextLevel piecewise OG formula.
    for (level, needed) in [
        (0, 7),
        (1, 9),
        (14, 35),
        (15, 37),
        (16, 42),
        (29, 107),
        (30, 112),
        (31, 121),
        (40, 202),
    ] {
        assert_eq!(player::get_xp_needed_for_next_level(level), needed);
    }
    let mut p = player_at(64.0);
    p.give_experience_points(7); // exactly level 1
    assert_eq!(p.experience_level, 1);
    assert_eq!(p.experience_progress, 0.0);
    assert_eq!(p.total_experience, 7);
    assert_eq!(p.score, 7, "giveExperiencePoints increases score");
    p.give_experience_points(9); // level 2 (needs 9)
    assert_eq!(p.experience_level, 2);
    assert_eq!(p.total_experience, 16);
    // Partial progress.
    let mut p = player_at(64.0);
    p.give_experience_points(3);
    assert_eq!(p.experience_level, 0);
    assert!((p.experience_progress - 3.0 / 7.0).abs() < 1e-6);
    // Large grant crosses piecewise boundaries; total kept.
    let mut p = player_at(64.0);
    p.give_experience_points(1395); // OG total for level 30
    assert_eq!(p.experience_level, 30);
    assert!(
        p.experience_progress.abs() < 1e-4,
        "{}",
        p.experience_progress
    );
    assert_eq!(p.total_experience, 1395);
    // Negative points level down / clamp at zero.
    p.give_experience_points(-1395);
    assert_eq!(p.experience_level, 0);
    assert_eq!(p.experience_progress, 0.0);
    assert_eq!(p.total_experience, 0);
    p.give_experience_levels(-5);
    assert_eq!(p.experience_level, 0);
    assert_eq!(p.total_experience, 0);
}

#[test]
fn death_screen_layout_and_respawn_flow() {
    // Exact OG layout at 480x270.
    let buttons = death_screen::buttons(480, 270, false, 0);
    assert_eq!(buttons.len(), 2);
    assert_eq!(buttons[0].label, "deathScreen.respawn");
    assert_eq!(
        (
            buttons[0].widget.x,
            buttons[0].widget.y,
            buttons[0].widget.width,
            buttons[0].widget.height
        ),
        (140, 270 / 4 + 72, 200, 20)
    );
    assert_eq!(buttons[1].label, "deathScreen.titleScreen");
    assert_eq!(buttons[1].widget.y, 270 / 4 + 96);
    assert!(!buttons[0].widget.active, "delay: inactive at ticker 0");
    let buttons = death_screen::buttons(480, 270, false, 20);
    assert!(buttons[0].widget.active && buttons[1].widget.active);
    assert_eq!(death_screen::title_key(false), "deathScreen.title");
    assert_eq!(death_screen::title_key(true), "deathScreen.title.hardcore");
    assert!(!death_screen::should_close_on_esc());
    assert!(!death_screen::is_pause_screen());

    // Menu flow: death -> delay -> respawn pending.
    let mut menu = MenuState::new();
    menu.on_data_ready(1);
    menu.screen = AppScreen::InGame;
    menu.on_player_death(42, Some(player::DEATH_MESSAGE_FALL));
    assert_eq!(menu.screen, AppScreen::Death);
    assert_eq!(menu.death_score, 42);
    menu.on_button("death_respawn", 1);
    assert_eq!(menu.pending, None, "buttons inactive before tick 20");
    for _ in 0..20 {
        menu.tick_death();
    }
    menu.on_button("death_respawn", 1);
    assert_eq!(menu.pending, Some(PendingAction::Respawn));
    menu.pending = None;
    menu.on_respawned();
    assert_eq!(menu.screen, AppScreen::InGame);

    // Title path: confirm screen, delay, yes = save+quit,
    // no = respawn. Back on Death does nothing.
    menu.on_player_death(7, None);
    assert!(menu.on_back());
    assert_eq!(menu.screen, AppScreen::Death);
    for _ in 0..20 {
        menu.tick_death();
    }
    menu.on_button("death_title", 1);
    assert_eq!(menu.screen, AppScreen::ConfirmDeathTitle);
    menu.on_button("confirm_yes", 1);
    assert_eq!(menu.pending, None, "confirm delay 20");
    for _ in 0..20 {
        menu.tick_death();
    }
    menu.on_button("confirm_no", 1);
    assert_eq!(menu.pending, Some(PendingAction::Respawn));
}

#[test]
fn respawn_clears_inventory_xp_score_keep_false() {
    let mut p = player_at(70.0);
    p.grant_starter_loadout();
    p.give_experience_points(100);
    p.living.set_health(0.0);
    p.living.dead = true;
    p.food_data.set_food_level(3);
    p.respawn(Vec3::new(0.5, 64.0, 0.5), false);
    assert_eq!(p.living.get_health(), 20.0);
    assert!(!p.living.is_dead_or_dying());
    assert_eq!(p.food_data.get_food_level(), 20);
    assert_eq!(p.food_data.get_saturation_level(), 5.0);
    assert!(p.inventory.is_empty(), "keepInventory false clears");
    assert_eq!(p.experience_level, 0);
    assert_eq!(p.total_experience, 0);
    assert_eq!(p.score, 0);
    assert_eq!(p.entity().position, Vec3::new(0.5, 64.0, 0.5));
    assert_eq!(p.living.entity.air_supply, 300);
    // keepInventory true transfers inventory/XP/score.
    let mut p = player_at(70.0);
    p.grant_starter_loadout();
    p.give_experience_points(100);
    let level = p.experience_level;
    p.respawn(Vec3::new(0.5, 64.0, 0.5), true);
    assert!(!p.inventory.is_empty());
    assert_eq!(p.experience_level, level);
    assert_eq!(p.score, 100);
}

fn health_state(health: f32, food: i32) -> PlayerHealthState {
    PlayerHealthState {
        health,
        max_health: 20.0,
        absorption: 0.0,
        armor: 0,
        food_level: food,
        saturation_level: 5.0,
        air_supply: 300,
        max_air_supply: 300,
        eye_in_water: false,
        hardcore: false,
        has_hunger_effect: false,
    }
}

#[test]
fn hud_layout_math_and_icon_selection() {
    let hud = Hud::new();
    // 480x270: xLeft 149, xRight 331, yLineBase 231.
    let icons = hud.player_health_icons(480, 270, &health_state(20.0, 20));
    let hearts: Vec<_> = icons
        .iter()
        .filter(|i| i.sprite.contains("heart"))
        .collect();
    assert_eq!(hearts.len(), 20, "10 containers + 10 full");
    assert!(hearts.iter().all(|i| i.y == 231));
    let containers: Vec<_> = hearts
        .iter()
        .filter(|i| i.sprite == "hud/heart/container")
        .collect();
    assert_eq!(containers.len(), 10);
    assert_eq!(containers.iter().map(|i| i.x).min(), Some(149));
    assert_eq!(containers.iter().map(|i| i.x).max(), Some(149 + 72));
    let food: Vec<_> = icons.iter().filter(|i| i.sprite.contains("food")).collect();
    assert_eq!(food.len(), 20, "10 empty + 10 full");
    assert_eq!(food.iter().map(|i| i.x).max(), Some(331 - 9));
    assert_eq!(food.iter().map(|i| i.x).min(), Some(331 - 72 - 9));
    assert!(icons.iter().all(|i| !i.sprite.contains("armor")));
    assert!(icons.iter().all(|i| !i.sprite.contains("air")));

    // Half heart / half food: health 19, food 19.
    let icons = hud.player_health_icons(480, 270, &health_state(19.0, 19));
    assert_eq!(
        icons
            .iter()
            .filter(|i| i.sprite == "hud/heart/half")
            .count(),
        1
    );
    assert_eq!(
        icons
            .iter()
            .filter(|i| i.sprite == "hud/heart/full")
            .count(),
        9
    );
    assert_eq!(
        icons.iter().filter(|i| i.sprite == "hud/food_half").count(),
        1
    );
    assert_eq!(
        icons.iter().filter(|i| i.sprite == "hud/food_full").count(),
        9
    );
    // Health 1: one half heart, rest containers only.
    let icons = hud.player_health_icons(480, 270, &health_state(1.0, 0));
    assert_eq!(
        icons
            .iter()
            .filter(|i| i.sprite == "hud/heart/half")
            .count(),
        1
    );
    assert_eq!(
        icons.iter().filter(|i| i.sprite == "hud/food_full").count(),
        0
    );
    // Hardcore variants.
    let mut state = health_state(19.0, 20);
    state.hardcore = true;
    let icons = hud.player_health_icons(480, 270, &state);
    assert!(icons
        .iter()
        .any(|i| i.sprite == "hud/heart/container_hardcore"));
    assert!(icons.iter().any(|i| i.sprite == "hud/heart/hardcore_half"));
    assert!(icons.iter().any(|i| i.sprite == "hud/heart/hardcore_full"));
    // Armor row above hearts when armor > 0: armor 5 =
    // 2 full + 1 half + 7 empty at y 221.
    let mut state = health_state(20.0, 20);
    state.armor = 5;
    let icons = hud.player_health_icons(480, 270, &state);
    let armor: Vec<_> = icons
        .iter()
        .filter(|i| i.sprite.contains("armor"))
        .collect();
    assert_eq!(armor.len(), 10);
    assert!(armor.iter().all(|i| i.y == 221));
    assert_eq!(
        armor
            .iter()
            .filter(|i| i.sprite == "hud/armor_full")
            .count(),
        2
    );
    assert_eq!(
        armor
            .iter()
            .filter(|i| i.sprite == "hud/armor_half")
            .count(),
        1
    );
    // Air bubbles code path: half air underwater shows
    // bubbles above food row (y 221), right aligned.
    let mut state = health_state(20.0, 20);
    state.air_supply = 150;
    state.eye_in_water = true;
    let icons = hud.player_health_icons(480, 270, &state);
    let air: Vec<_> = icons.iter().filter(|i| i.sprite == "hud/air").collect();
    assert!(!air.is_empty());
    assert!(air.iter().all(|i| i.y == 221));
    // Full air, not underwater: hidden (G9 water pending).
    let icons = hud.player_health_icons(480, 270, &health_state(20.0, 20));
    assert!(icons.iter().all(|i| !i.sprite.starts_with("hud/air")));
}

#[test]
fn xp_bar_geometry_and_creative_hiding() {
    // Bar 182x5 at ((480-182)/2, 270-29) = (149, 241),
    // above hotbar (248) and below hearts (231+9=240).
    let (bg, progress) = experience_bar::layout(480, 270, 0.5, 7).unwrap();
    assert_eq!(bg, (149, 241, 182, 5));
    assert_eq!(progress, Some((149, 241, 91, 5)), "0.5*183 = 91");
    assert_eq!(experience_bar::progress_width(1.0), 183, "OG *183");
    assert_eq!(experience_bar::progress_width(0.0), 0);
    let (_, none) = experience_bar::layout(480, 270, 0.0, 7).unwrap();
    assert_eq!(none, None);
    assert!(experience_bar::layout(480, 270, 0.5, 0).is_none());
    // Level number centred at height-35.
    assert_eq!(
        contextual_bar::experience_level_pos(480, 270, 12),
        (234, 235)
    );
    // Creative/spectator hide hearts/food/XP (OG gates);
    // survival/adventure show.
    assert!(hud::can_hurt_player(GameType::Survival));
    assert!(hud::can_hurt_player(GameType::Adventure));
    assert!(!hud::can_hurt_player(GameType::Creative));
    assert!(!hud::can_hurt_player(GameType::Spectator));
    assert!(hud::has_experience(GameType::Survival));
    assert!(!hud::has_experience(GameType::Creative));
    assert!(!hud::has_experience(GameType::Spectator));
    // Selected-name y: -59 survival, -45 creative (+14).
    assert_eq!(hud::selected_name_y(270, true), 211);
    assert_eq!(hud::selected_name_y(270, false), 225);
}

#[test]
fn player_nbt_survival_round_trip() {
    let registries = BuiltInRegistries::bootstrap();
    let mut p = player_at(64.0);
    p.grant_starter_loadout();
    p.living.set_health(13.5);
    p.living.hurt_time = 4;
    p.food_data.set_food_level(17);
    p.food_data.set_saturation(2.5);
    p.food_data.add_exhaustion(1.25);
    p.give_experience_points(50);
    p.living.entity.air_supply = 210;
    let save = PlayerSave::from_player(&p, &registries);
    let tag = save.to_tag();
    // OG field names/types present.
    assert_eq!(tag.get_float_or("Health", 0.0), 13.5);
    assert_eq!(tag.get_short_or("HurtTime", 0), 4);
    assert_eq!(tag.get_short_or("Air", 0), 210);
    assert_eq!(tag.get_int_or("foodLevel", 0), 17);
    assert_eq!(tag.get_float_or("foodSaturationLevel", 0.0), 2.5);
    assert_eq!(tag.get_float_or("foodExhaustionLevel", 0.0), 1.25);
    assert_eq!(tag.get_int_or("XpLevel", 0), p.experience_level);
    assert_eq!(tag.get_int_or("XpTotal", 0), 50);
    assert_eq!(tag.get_int_or("Score", 0), 50);
    assert!((tag.get_float_or("XpP", 0.0) - p.experience_progress).abs() < 1e-6);
    // Round-trip into a fresh player.
    let back = PlayerSave::from_tag(&tag);
    let mut q = player_at(70.0);
    back.apply(&mut q, &registries);
    assert_eq!(q.living.get_health(), 13.5);
    assert_eq!(q.food_data.get_food_level(), 17);
    assert_eq!(q.food_data.get_saturation_level(), 2.5);
    assert_eq!(q.food_data.get_exhaustion_level(), 1.25);
    assert_eq!(q.experience_level, p.experience_level);
    assert_eq!(q.total_experience, 50);
    assert_eq!(q.score, 50);
    assert_eq!(q.living.entity.air_supply, 210);
    assert!(!q.inventory.is_empty());
    // Old saves without G3 fields load OG defaults.
    let mut old = PlayerSave::from_tag(&tag);
    old.health = 20.0;
    let empty = mcrust::net::minecraft::nbt::compound_tag::CompoundTag::new();
    let defaults = PlayerSave::from_tag(&empty);
    assert_eq!(defaults.health, 20.0);
    assert_eq!(defaults.food_level, 20);
    assert_eq!(defaults.food_saturation_level, 5.0);
    assert_eq!(defaults.air, 300);
    assert_eq!(defaults.xp_level, 0);
    let _ = ItemStack::EMPTY;
}
