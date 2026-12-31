//! C6 player physics/collision/input tests. Fixtures are
//! hand-derived from the decompiled OG algorithms (transcription,
//! not a Java oracle): gravity 0.08, vertical drag 0.98,
//! horizontal friction 0.6*0.91, jump 0.42, speed 0.1,
//! input scale 0.98, sprint x1.3, step height 0.6.

use mcrust::net::minecraft::client::delta_tracker__timer::Timer;
use mcrust::net::minecraft::client::player::keyboard_input::{tick as kb_tick, MovementKeys};
use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::world::entity::entity::CollisionWorld;
use mcrust::net::minecraft::world::entity::player::input::Input;
use mcrust::net::minecraft::world::phys::vec3::Vec3;
use mcrust::platform::touch::TouchControls;
use std::collections::HashSet;

#[derive(Default)]
struct FakeWorld {
    solid: HashSet<(i32, i32, i32)>,
    friction: f32,
}
impl FakeWorld {
    fn floor(y: i32) -> Self {
        let mut solid = HashSet::new();
        for x in -10..=10 {
            for z in -10..=10 {
                solid.insert((x, y, z));
            }
        }
        Self {
            solid,
            friction: 0.6,
        }
    }
}
impl CollisionWorld for FakeWorld {
    fn is_solid(&self, x: i32, y: i32, z: i32) -> bool {
        self.solid.contains(&(x, y, z))
    }
    fn block_friction(&self, _x: i32, _y: i32, _z: i32) -> f32 {
        self.friction
    }
}

fn settle(player: &mut LocalPlayer, world: &FakeWorld, ticks: usize) {
    for _ in 0..ticks {
        player.tick(world);
    }
}

#[test]
fn gravity_fall_curve_matches_og_recurrence() {
    // No floor: vy_{n+1} = (vy_n - 0.08) * 0.98 after move;
    // position accumulates vy before gravity each tick.
    let world = FakeWorld::default();
    let mut p = LocalPlayer::new(Vec3::new(0.5, 100.0, 0.5));
    let mut expected_y = 100.0f64;
    let mut vy = 0.0f64;
    for _ in 0..20 {
        p.tick(&world);
        expected_y += vy;
        vy = (vy - 0.08) * 0.98;
        assert!(
            (p.entity().position.y - expected_y).abs() < 1e-5,
            "y {} vs {expected_y}",
            p.entity().position.y
        );
    }
    // Terminal velocity approaches -0.08*0.98/0.02 = -3.92.
    settle(&mut p, &world, 400);
    assert!(p.entity().delta_movement.y > -3.93 && p.entity().delta_movement.y < -3.90);
}

#[test]
fn lands_on_ground_and_on_ground_flag() {
    let world = FakeWorld::floor(63);
    let mut p = LocalPlayer::new(Vec3::new(0.5, 70.0, 0.5));
    settle(&mut p, &world, 60);
    assert!((p.entity().position.y - 64.0).abs() < 1e-9);
    assert!(p.entity().on_ground());
    assert_eq!(p.entity().fall_distance, 0.0);
}

#[test]
fn jump_apex_about_one_and_quarter_blocks() {
    let world = FakeWorld::floor(63);
    let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    settle(&mut p, &world, 5);
    p.input.key_presses.jump = true;
    let mut apex = 64.0f64;
    for _ in 0..30 {
        p.tick(&world);
        apex = apex.max(p.entity().position.y);
        p.input.key_presses.jump = false;
    }
    // OG jump 0.42 with gravity/drag: apex ~1.25 blocks.
    assert!(apex > 65.20 && apex < 65.30, "apex {apex}");
    settle(&mut p, &world, 30);
    assert!((p.entity().position.y - 64.0).abs() < 1e-9);
}

#[test]
fn held_jump_repeats_after_no_jump_delay() {
    let world = FakeWorld::floor(63);
    let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    settle(&mut p, &world, 5);
    p.input.key_presses.jump = true;
    let mut airborne_ticks = 0;
    for _ in 0..60 {
        p.tick(&world);
        if !p.entity().on_ground() {
            airborne_ticks += 1;
        }
    }
    assert!(airborne_ticks > 20, "held jump should re-jump");
}

#[test]
fn wall_collision_stops_and_slides() {
    let mut world = FakeWorld::floor(63);
    for y in 64..=66 {
        for z in -2..=10 {
            world.solid.insert((3, y, z));
        }
    }
    let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    settle(&mut p, &world, 3);
    // yaw -90 = east (+X); forward + strafe right (south +Z
    // when facing east? right hand side) -> slide along wall.
    p.living.entity.set_rotation(-90.0, 0.0);
    p.input.move_vector = mcrust::net::minecraft::world::phys::vec2::Vec2::new(-0.7, 0.7);
    p.input.key_presses.forward = true;
    for _ in 0..40 {
        p.tick(&world);
    }
    // Half width 0.3: x stops at 3 - 0.3 = 2.7.
    assert!(
        (p.entity().position.x - 2.7).abs() < 0.01,
        "x {}",
        p.entity().position.x
    );
    assert!(
        p.entity().position.z > 1.5,
        "should slide, z {}",
        p.entity().position.z
    );
}

#[test]
fn step_up_half_block_but_not_full_block() {
    // OG step height 0.6: cannot step a full 1.0 block.
    let mut world = FakeWorld::floor(63);
    world.solid.insert((2, 64, 0));
    let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    settle(&mut p, &world, 3);
    p.living.entity.set_rotation(-90.0, 0.0);
    p.input.move_vector = mcrust::net::minecraft::world::phys::vec2::Vec2::new(0.0, 1.0);
    p.input.key_presses.forward = true;
    for _ in 0..60 {
        p.tick(&world);
    }
    assert!(
        p.entity().position.x < 1.75,
        "full block blocks: x {}",
        p.entity().position.x
    );
    assert!((p.entity().position.y - 64.0).abs() < 1e-9);
}

#[test]
fn walk_speed_and_friction_stop() {
    let world = FakeWorld::floor(63);
    let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    settle(&mut p, &world, 3);
    p.living.entity.set_rotation(0.0, 0.0); // south +Z
    p.input.move_vector = mcrust::net::minecraft::world::phys::vec2::Vec2::new(0.0, 1.0);
    p.input.key_presses.forward = true;
    for _ in 0..39 {
        p.tick(&world);
    }
    let z_before = p.entity().position.z;
    p.tick(&world);
    let speed = p.entity().position.z - z_before;
    // Steady state ~0.215 blocks/tick (4.3 m/s walk).
    assert!(speed > 0.19 && speed < 0.24, "speed {speed}");
    let z0 = p.entity().position.z;
    p.input.move_vector = Default::default();
    p.input.key_presses = Input::EMPTY;
    settle(&mut p, &world, 40);
    let stop_distance = p.entity().position.z - z0;
    assert!(
        stop_distance > 0.1 && stop_distance < 0.6,
        "stop {stop_distance}"
    );
    assert!(p.entity().delta_movement.horizontal_distance() < 0.01);
}

#[test]
fn sprint_is_faster_and_sneak_slower() {
    let run = |sprint: bool, sneak: bool| {
        let world = FakeWorld::floor(63);
        let mut p = LocalPlayer::new(Vec3::new(-8.5, 64.0, 0.5));
        settle(&mut p, &world, 3);
        p.living.entity.set_rotation(-90.0, 0.0);
        p.input.move_vector = mcrust::net::minecraft::world::phys::vec2::Vec2::new(0.0, 1.0);
        p.input.key_presses.forward = true;
        p.input.key_presses.sprint = sprint;
        p.input.key_presses.shift = sneak;
        for _ in 0..40 {
            p.tick(&world);
        }
        p.entity().delta_movement.horizontal_distance()
    };
    let walk = run(false, false);
    let sprint = run(true, false);
    let sneak = run(false, true);
    assert!(sprint > walk * 1.2, "sprint {sprint} walk {walk}");
    assert!(sneak < walk * 0.5, "sneak {sneak} walk {walk}");
}

#[test]
fn pitch_clamp_and_keyboard_input() {
    let mut p = LocalPlayer::new(Vec3::ZERO);
    p.living.entity.set_rotation(370.0, 120.0);
    assert_eq!(p.living.entity.y_rot, 10.0);
    assert_eq!(p.living.entity.x_rot, 90.0);
    let mut input = Default::default();
    kb_tick(
        &mut input,
        MovementKeys {
            up: true,
            right: true,
            jump: true,
            ..Default::default()
        },
    );
    assert!(input.key_presses.forward && input.key_presses.right && input.key_presses.jump);
    // Vec2(left=-1, forward=1) normalized.
    assert!((input.move_vector.x + std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    assert!((input.move_vector.y - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
}

#[test]
fn timer_partial_tick() {
    let mut timer = Timer::new(20.0, 0);
    assert_eq!(timer.advance_game_time(50), 1);
    assert_eq!(timer.advance_game_time(75), 0);
    assert!((timer.get_game_time_delta_partial_tick(false) - 0.5).abs() < 1e-6);
    assert_eq!(timer.advance_game_time(175), 2);
}

#[test]
fn touch_multitouch_move_look_jump() {
    let mut touch = TouchControls::new();
    touch.set_size(2400.0, 1080.0);
    let (jx, jy, jr) = touch.joystick_layout();
    // Joystick push forward (up on screen).
    touch.on_touch(0, 1, jx, jy - jr);
    // Look drag on right side simultaneously.
    touch.on_touch(5, 2, 1800.0, 400.0);
    touch.on_touch(2, 2, 1900.0, 420.0);
    // Jump button third pointer.
    let buttons = touch.buttons();
    let (_, bx, by, _) = buttons[0];
    touch.on_touch(5, 3, bx, by);
    let input = touch.client_input();
    assert!(input.key_presses.forward);
    assert!(input.key_presses.jump);
    assert!(input.move_vector.y > 0.9);
    let (dyaw, dpitch) = touch.take_look_delta();
    assert!((dyaw - 25.0).abs() < 0.01 && (dpitch - 5.0).abs() < 0.01);
    // Release joystick: movement stops, jump still held.
    touch.on_touch(6, 1, jx, jy);
    let input = touch.client_input();
    assert!(!input.key_presses.forward && input.key_presses.jump);
}
