//! G11 bobbing + movement feel + animations tests.
//! Fixtures hand-derived from decompiled OG 26.4.1
//! (tools/evidence_g11.py, 114 checks), not a Java oracle:
//! bob target min(0.1, horizontal speed) lerp 0.4,
//! bobView translate/rotate coefficients, sprint FOV
//! modifier 1.15, Camera smoothing 0.5 + clamp 0.1..1.5,
//! crouch eye 1.27, swim eye 0.4, swing duration 6,
//! swimAmount step 0.09, death fall sqrt curve.

use std::collections::HashSet;

use mcrust::net::minecraft::client::camera::CameraAnimState;
use mcrust::net::minecraft::client::entity::client_avatar_state::ClientAvatarState;
use mcrust::net::minecraft::client::model::animation_utils::bob_model_part;
use mcrust::net::minecraft::client::model::geom::model_part::ModelPart;
use mcrust::net::minecraft::client::model::humanoid_model::HumanoidAnimState;
use mcrust::net::minecraft::client::model::player::player_model::PlayerModel;
use mcrust::net::minecraft::client::player::abstract_client_player::{
    bob_target, field_of_view_modifier,
};
use mcrust::net::minecraft::client::player::first_person_hands_and_items::FirstPersonHandsAndItems;
use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::client::renderer::entity::living_entity_renderer::{
    death_fall, has_red_overlay, RED_OVERLAY,
};
use mcrust::net::minecraft::client::renderer::game_renderer::{bob_hurt, bob_matrix, bob_view};
use mcrust::net::minecraft::world::entity::entity::CollisionWorld;
use mcrust::net::minecraft::world::entity::player::input::Input;
use mcrust::net::minecraft::world::entity::pose::Pose;
use mcrust::net::minecraft::world::item::item_stack::ItemStack;
use mcrust::net::minecraft::world::phys::vec2::Vec2;
use mcrust::net::minecraft::world::phys::vec3::Vec3;
use mcrust::platform::render_math::{Mat4, PoseStack};

#[derive(Default)]
struct FakeWorld {
    solid: HashSet<(i32, i32, i32)>,
}
impl FakeWorld {
    fn floor(y: i32, range: i32) -> Self {
        let mut solid = HashSet::new();
        for x in -range..=range {
            for z in -range..=range {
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

fn close(a: f32, b: f32, eps: f32, label: &str) {
    assert!((a - b).abs() < eps, "{label}: {a} vs {b}");
}

#[test]
fn bob_target_caps_at_point_one_walk_and_sprint() {
    // OG AbstractClientPlayer.updateBob: tBob =
    // min(0.1F, horizontal deltaMovement) on ground, else
    // 0. Walk steady speed ~0.215, sprint ~0.28: both cap
    // at 0.1 (sprint does NOT raise bob amplitude).
    close(bob_target(true, false, false, 0.215), 0.1, 1e-6, "walk cap");
    close(
        bob_target(true, false, false, 0.28),
        0.1,
        1e-6,
        "sprint cap",
    );
    close(bob_target(true, false, false, 0.05), 0.05, 1e-6, "slow");
    close(bob_target(false, false, false, 0.28), 0.0, 1e-6, "airborne");
    close(bob_target(true, true, false, 0.28), 0.0, 1e-6, "dead");
    close(bob_target(true, false, true, 0.28), 0.0, 1e-6, "swimming");
}

#[test]
fn bob_amount_lerps_point_four_and_walk_phase_accumulates() {
    let mut state = ClientAvatarState::new();
    // bob += (tBob-bob)*0.4 from 0 toward 0.1.
    let mut expected = 0.0f32;
    for _ in 0..10 {
        state.update_bob(0.1);
        expected += (0.1 - expected) * 0.4;
        close(state.bob(), expected, 1e-6, "bob lerp");
    }
    assert!(state.bob() > 0.099 && state.bob() <= 0.1);
    // walkDist: LocalPlayer.move adds horizontal*0.6;
    // backwards interpolation extrapolates (OG formula).
    state.tick(Vec3::ZERO, Vec3::ZERO);
    state.add_walk_distance(0.215 * 0.6);
    let walk = state.get_backwards_interpolated_walk_distance(0.5);
    close(walk, -(0.129 + 0.129 * 0.5), 1e-5, "backwards walkDist");
}

#[test]
fn simulated_walk_and_sprint_bob_amplitude_and_phase_rate() {
    let run = |sprint: bool| {
        let world = FakeWorld::floor(63, 40);
        let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
        for _ in 0..5 {
            p.tick(&world);
        }
        p.living.entity.set_rotation(0.0, 0.0);
        p.input.move_vector = Vec2::new(0.0, 1.0);
        p.input.key_presses.forward = true;
        p.input.key_presses.sprint = sprint;
        let mut max_bob = 0.0f32;
        for _ in 0..60 {
            p.tick(&world);
            max_bob = max_bob.max(p.avatar_state.bob());
        }
        (max_bob, p.avatar_state.walk_dist())
    };
    let (walk_bob, walk_dist) = run(false);
    let (sprint_bob, sprint_dist) = run(true);
    // Both saturate at the 0.1 cap (never above).
    assert!(walk_bob > 0.095 && walk_bob <= 0.1, "walk bob {walk_bob}");
    assert!(
        sprint_bob > 0.095 && sprint_bob <= 0.1,
        "sprint bob {sprint_bob}"
    );
    // Phase advances faster sprinting (more distance).
    assert!(
        sprint_dist > walk_dist * 1.15,
        "walkDist sprint {sprint_dist} walk {walk_dist}"
    );
}

#[test]
fn bob_view_matrix_matches_og_coefficients() {
    // walk phase 0.5 => sin(0.5*pi)=1, cos=0:
    // translate (bob*0.5, 0, 0), rotZ bob*3 deg,
    // rotX |cos(0.5pi-0.2)*bob|*5 deg.
    let mut pose = PoseStack::new();
    bob_view(&mut pose, 0.5, 0.1);
    let m = pose.last();
    close(m.0[12], 0.05, 1e-6, "bobView tx");
    close(m.0[13], 0.0, 1e-6, "bobView ty");
    // walk 0 => translate (0, -bob, 0).
    let mut pose0 = PoseStack::new();
    bob_view(&mut pose0, 0.0, 0.1);
    let m0 = pose0.last();
    close(m0.0[12], 0.0, 1e-6, "bobView tx0");
    close(m0.0[13], -0.1, 1e-6, "bobView ty0");
    // bobView option off + no hurt/death = identity.
    let off = bob_matrix(false, 0.5, 0.1, false, 0.0, -1.0, 10, 0.0, 1.0);
    assert_eq!(off, Mat4::IDENTITY);
    let on = bob_matrix(true, 0.5, 0.1, false, 0.0, -1.0, 10, 0.0, 1.0);
    assert_ne!(on, Mat4::IDENTITY);
}

#[test]
fn hurt_tilt_and_death_roll_match_og() {
    // hurtTime=5 of 10: hurt = sin((0.5)^4*pi);
    // tilt = -hurt*14*strength around Z (dir 0).
    let mut pose = PoseStack::new();
    bob_hurt(&mut pose, false, 0.0, 5.0, 10, 0.0, 1.0);
    let m = pose.last();
    let hurt = (0.5f32.powi(4) * std::f32::consts::PI).sin();
    let expected_sin = (-hurt * 14.0).to_radians().sin();
    close(m.0[1], expected_sin, 1e-5, "hurt tilt sin");
    // damageTiltStrength 0 => identity.
    let mut pose_zero = PoseStack::new();
    bob_hurt(&mut pose_zero, false, 0.0, 5.0, 10, 0.0, 0.0);
    assert_eq!(pose_zero.last(), Mat4::IDENTITY);
    // Death roll at deathTime 20: 40-8000/220 deg.
    let mut pose_dead = PoseStack::new();
    bob_hurt(&mut pose_dead, true, 20.0, -1.0, 10, 0.0, 1.0);
    let roll = (40.0f32 - 8000.0 / 220.0).to_radians();
    close(pose_dead.last().0[1], roll.sin(), 1e-5, "death roll sin");
    // hurtTime < 0 and alive: identity.
    let mut pose_alive = PoseStack::new();
    bob_hurt(&mut pose_alive, false, 0.0, -1.0, 10, 0.0, 1.0);
    assert_eq!(pose_alive.last(), Mat4::IDENTITY);
}

#[test]
fn fov_modifier_walk_sprint_fly_and_effect_scale() {
    // Walk: attribute 0.1 / walkingSpeed 0.1 => 1.0.
    close(
        field_of_view_modifier(false, 0.1, 0.1, true, 1.0, None, false),
        1.0,
        1e-6,
        "walk fov",
    );
    // Sprint: attribute 0.13 => (1.3+1)/2 = 1.15.
    close(
        field_of_view_modifier(false, 0.13, 0.1, true, 1.0, None, false),
        1.15,
        1e-6,
        "sprint fov",
    );
    // Flying x1.1; flying+sprint 1.265.
    close(
        field_of_view_modifier(true, 0.1, 0.1, true, 1.0, None, false),
        1.1,
        1e-6,
        "fly fov",
    );
    close(
        field_of_view_modifier(true, 0.13, 0.1, true, 1.0, None, false),
        1.265,
        1e-6,
        "fly sprint fov",
    );
    // fovEffectScale 0 kills the effect; 0.5 halves it.
    close(
        field_of_view_modifier(false, 0.13, 0.1, true, 0.0, None, false),
        1.0,
        1e-6,
        "effect scale 0",
    );
    close(
        field_of_view_modifier(false, 0.13, 0.1, true, 0.5, None, false),
        1.075,
        1e-6,
        "effect scale 0.5",
    );
    // Recorded unreachable branches: bow full draw x0.85,
    // spyglass scoping 0.1 (no starter item uses either).
    close(
        field_of_view_modifier(false, 0.1, 0.1, true, 1.0, Some(20), false),
        0.85,
        1e-6,
        "bow fov",
    );
    close(
        field_of_view_modifier(false, 0.1, 0.1, true, 1.0, None, true),
        0.1,
        1e-6,
        "scope fov",
    );
}

#[test]
fn camera_fov_smoothing_clamp_death_and_fluid() {
    let mut cam = CameraAnimState::new(1.62);
    // Modifier lerps 0.5/tick toward sprint 1.15.
    cam.tick(1.62, 1.15);
    close(cam.fov_modifier, 1.075, 1e-6, "fov lerp 1");
    cam.tick(1.62, 1.15);
    close(cam.fov_modifier, 1.1125, 1e-6, "fov lerp 2");
    // Clamp 0.1..1.5.
    let mut cam2 = CameraAnimState::new(1.62);
    for _ in 0..20 {
        cam2.tick(1.62, 3.0);
    }
    close(cam2.fov_modifier, 1.5, 1e-6, "fov clamp high");
    // calculateFov cap 135 at options 110 * 1.5.
    close(
        cam2.calculate_fov(1.0, 110, 1.0, None, false),
        135.0,
        1e-4,
        "fov cap",
    );
    // Death zoom at deathTime 20: zoom=(1-500/520)*2+1
    // =1.0769; fov 70/1.0769 = 65.0.
    let cam3 = CameraAnimState::new(1.62);
    close(
        cam3.calculate_fov(0.0, 70, 1.0, Some(20), false),
        65.0,
        0.01,
        "death fov",
    );
    // Water narrowing x0.85714287.
    close(
        cam3.calculate_fov(0.0, 70, 1.0, None, true),
        60.0,
        0.01,
        "fluid fov",
    );
    // HUD FOV base 70, same modify.
    close(
        cam3.calculate_hud_fov(0.0, 1.0, None, false),
        70.0,
        1e-6,
        "hud",
    );
    close(
        cam3.calculate_hud_fov(0.0, 1.0, None, true),
        60.0,
        0.01,
        "hud fluid",
    );
}

#[test]
fn sneak_eye_transition_smoothed_and_pose_dims() {
    let world = FakeWorld::floor(63, 6);
    let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    for _ in 0..5 {
        p.tick(&world);
    }
    assert_eq!(p.living.entity.pose, Pose::Standing);
    close(p.living.entity.eye_height, 1.62, 1e-6, "stand eye");
    close(p.living.entity.height, 1.8, 1e-6, "stand height");
    p.input.key_presses.shift = true;
    p.tick(&world);
    assert_eq!(p.living.entity.pose, Pose::Crouching);
    close(p.living.entity.eye_height, 1.27, 1e-6, "crouch eye");
    close(p.living.entity.height, 1.5, 1e-6, "crouch height");
    assert!(p.crouching);
    // Camera eye glides 0.5/tick: 1.62 -> 1.445 -> 1.3575.
    let mut cam = CameraAnimState::new(1.62);
    cam.tick(1.27, 1.0);
    close(cam.eye_height, 1.445, 1e-6, "eye glide 1");
    close(cam.interpolated_eye_height(0.5), 1.5325, 1e-6, "eye interp");
    cam.tick(1.27, 1.0);
    close(cam.eye_height, 1.3575, 1e-6, "eye glide 2");
    // Release shift: back to standing.
    p.input.key_presses.shift = false;
    p.tick(&world);
    assert_eq!(p.living.entity.pose, Pose::Standing);
    close(p.living.entity.eye_height, 1.62, 1e-6, "stand eye again");
}

#[test]
fn forced_crouch_and_crawl_under_low_ceiling() {
    // 1.5-high gap (ceiling block at y=66 over floor 63,
    // feet 64): standing 1.8 does not fit, crouch fits.
    let mut world = FakeWorld::floor(63, 6);
    for x in -6..=6 {
        for z in -6..=6 {
            world.solid.insert((x, 66, z));
        }
    }
    // Feet at 64.5: standing top 66.3 hits the ceiling,
    // crouch top 66.0 exactly fits (1.5 gap).
    let mut p = LocalPlayer::new(Vec3::new(0.5, 64.5, 0.5));
    p.tick(&world);
    assert_eq!(p.living.entity.pose, Pose::Crouching);
    assert!(p.crouching, "forced crouch keeps sneak speed flag");
    // 1-high gap: only swimming (crawl) fits.
    let mut world2 = FakeWorld::floor(63, 6);
    for x in -6..=6 {
        for z in -6..=6 {
            world2.solid.insert((x, 65, z));
        }
    }
    let mut p2 = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    p2.tick(&world2);
    assert_eq!(p2.living.entity.pose, Pose::Swimming);
    close(p2.living.entity.height, 0.6, 1e-6, "crawl height");
    close(p2.living.entity.eye_height, 0.4, 1e-6, "crawl eye");
}

#[test]
fn sneak_edge_backoff_stops_at_ledge() {
    // Floor only z<=0; player sneaks south toward edge.
    let mut world = FakeWorld::default();
    for x in -6..=6 {
        for z in -6..=0 {
            world.solid.insert((x, 63, z));
        }
    }
    let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    for _ in 0..5 {
        p.tick(&world);
    }
    p.living.entity.set_rotation(0.0, 0.0);
    p.input.move_vector = Vec2::new(0.0, 1.0);
    p.input.key_presses.forward = true;
    p.input.key_presses.shift = true;
    for _ in 0..80 {
        p.tick(&world);
    }
    // OG maybeBackOffFromEdge: stays on the ledge
    // (feet y=64, z before falling off; box half 0.3 so
    // centre can reach ~1.0+ but not fall).
    assert!(
        (p.entity().position.y - 64.0).abs() < 1e-9,
        "sneak fell: y {} z {}",
        p.entity().position.y,
        p.entity().position.z
    );
    assert!(p.entity().position.z > 0.8, "did not reach edge");
    // Without sneak the same walk falls off.
    let mut p2 = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    for _ in 0..5 {
        p2.tick(&world);
    }
    p2.living.entity.set_rotation(0.0, 0.0);
    p2.input.move_vector = Vec2::new(0.0, 1.0);
    p2.input.key_presses.forward = true;
    for _ in 0..80 {
        p2.tick(&world);
    }
    assert!(p2.entity().position.y < 63.0, "walk should fall off");
}

#[test]
fn swing_curve_timing_and_restart_gate() {
    let world = FakeWorld::floor(63, 6);
    let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    for _ in 0..3 {
        p.tick(&world);
    }
    // OG SwingAnimation.DEFAULT duration 6.
    assert!(p.living.swing(true));
    // Restart blocked while ticks in 1..=3.
    p.tick(&world);
    assert!(!p.living.swing(true), "restart at tick 1 blocked");
    p.tick(&world);
    p.tick(&world);
    p.tick(&world);
    // Animation progress over the swing (ticks/6).
    let mid = p.living.get_swing_animation(0.0);
    assert!(mid > 0.3 && mid < 0.7, "mid swing {mid}");
    for _ in 0..6 {
        p.tick(&world);
    }
    close(p.living.get_swing_animation(0.0), 0.0, 1e-6, "swing done");
    // Can swing again after completion.
    assert!(p.living.swing(true));
}

#[test]
fn equip_raise_lower_heights() {
    // OG FirstPersonHandsAndItems: heights move 0.4/tick,
    // stack swaps below 0.1, target swapScale^3 (main).
    let mut hands = FirstPersonHandsAndItems::new();
    let stack = ItemStack::new(1, 1);
    let empty = ItemStack::EMPTY;
    hands.tick(empty, empty, false, 1.0);
    hands.tick(empty, empty, false, 1.0);
    hands.tick(empty, empty, false, 1.0);
    close(hands.main_hand_height, 1.0, 1e-6, "empty raised");
    // Equip: height drops 0.4/tick until swap, then rises.
    let mut heights = Vec::new();
    for _ in 0..8 {
        hands.tick(stack, empty, false, 1.0);
        heights.push(hands.main_hand_height);
    }
    assert!(heights[0] < 1.0, "lowering {heights:?}");
    assert!(*heights.last().unwrap() > 0.9, "raised again {heights:?}");
    assert_eq!(hands.main_hand_item, stack);
}

#[test]
fn third_person_walk_limb_formulas() {
    // HumanoidModel walk: arm cos(pos*0.6662+pi)*2*speed
    // *0.5, leg cos(pos*0.6662)*1.4*speed (speedValue 1).
    let mut model = PlayerModel::new(false);
    let pos = 3.0f32;
    let speed = 0.8f32;
    model.setup_anim(
        &HumanoidAnimState {
            walk_animation_pos: pos,
            walk_animation_speed: speed,
            ..Default::default()
        },
        false,
        [true; 7],
    );
    let phase = pos * 0.6662;
    close(
        model.humanoid.root.get_child("right_leg").x_rot,
        phase.cos() * 1.4 * speed,
        1e-5,
        "right leg",
    );
    close(
        model.humanoid.root.get_child("left_leg").x_rot,
        (phase + std::f32::consts::PI).cos() * 1.4 * speed,
        1e-5,
        "left leg",
    );
    // Arms include idle bob (age 0: zRot offset, xRot +0).
    close(
        model.humanoid.root.get_child("right_arm").x_rot,
        (phase + std::f32::consts::PI).cos() * 2.0 * speed * 0.5,
        1e-5,
        "right arm",
    );
    // Duck walk zRot +-0.005 (plus idle bob z at age 0:
    // cos(0)*0.05+0.05=0.1 scaled +-1 on arms only).
    close(
        model.humanoid.root.get_child("right_leg").z_rot,
        0.005,
        1e-6,
        "right duck",
    );
    close(
        model.humanoid.root.get_child("left_leg").z_rot,
        -0.005,
        1e-6,
        "left duck",
    );
}

#[test]
fn idle_sway_bob_model_part() {
    // bobModelPart: zRot += scale*(cos(age*0.09)*0.05
    // +0.05), xRot += scale*sin(age*0.067)*0.05.
    let mut part = ModelPart::new(Vec::new(), Vec::new());
    bob_model_part(&mut part, 10.0, 1.0);
    let (x, z) = (part.x_rot, part.z_rot);
    close(z, (10.0f32 * 0.09).cos() * 0.05 + 0.05, 1e-6, "idle z");
    close(x, (10.0f32 * 0.067).sin() * 0.05, 1e-6, "idle x");
    let mut part2 = ModelPart::new(Vec::new(), Vec::new());
    bob_model_part(&mut part2, 10.0, -1.0);
    let (x2, z2) = (part2.x_rot, part2.z_rot);
    close(z2, -z, 1e-6, "idle z mirrored");
    close(x2, -x, 1e-6, "idle x mirrored");
}

#[test]
fn swim_amount_and_limb_cycle() {
    // swimAmount steps 0.09/tick toward pose target.
    let world = FakeWorld::floor(63, 6);
    let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    p.living.entity.pose = Pose::Swimming;
    p.living.entity.swim_amount_o = 0.0;
    p.living.entity.swim_amount = 0.0;
    // tick_animation runs inside player tick; pose may be
    // reset by update_player_pose on dry land, so drive
    // the entity update directly via tick then re-set.
    for _ in 0..5 {
        p.living.entity.pose = Pose::Swimming;
        p.tick(&world);
    }
    assert!(
        p.living.entity.swim_amount > 0.3,
        "swimAmount {}",
        p.living.entity.swim_amount
    );
    // Humanoid swim: head pitches to -pi/4 at full swim,
    // legs flutter 0.3 amplitude opposite phase.
    let mut model = PlayerModel::new(false);
    model.setup_anim(
        &HumanoidAnimState {
            walk_animation_pos: 7.0,
            walk_animation_speed: 1.0,
            swim_amount: 1.0,
            ..Default::default()
        },
        false,
        [true; 7],
    );
    close(
        model.humanoid.root.get_child("head").x_rot,
        -std::f32::consts::FRAC_PI_4,
        1e-5,
        "swim head",
    );
    // Leg flutter: right = 0.3*cos(7/0.33333334), left
    // phase +pi => opposite sign.
    let flutter = 0.3 * (7.0f32 * 0.33333334).cos();
    close(
        model.humanoid.root.get_child("right_leg").x_rot,
        flutter,
        1e-4,
        "swim right leg",
    );
    close(
        model.humanoid.root.get_child("left_leg").x_rot,
        -flutter,
        1e-4,
        "swim left leg",
    );
    // Arm phase 7 in 0..14: zRot lerps to pi -
    // 1.8707964*quad(7)/quad(14), xRot to 0.
    let quad = |x: f32| -65.0 * x + x * x;
    close(
        model.humanoid.root.get_child("right_arm").z_rot,
        std::f32::consts::PI - 1.8707964 * quad(7.0) / quad(14.0),
        1e-4,
        "swim arm z",
    );
}

#[test]
fn hurt_flash_overlay_and_walk_speed_kick() {
    assert!(has_red_overlay(5, 0));
    assert!(has_red_overlay(0, 3));
    assert!(!has_red_overlay(0, 0));
    // OverlayTexture red row 0xB2FF0000.
    close(RED_OVERLAY[3], 178.0 / 255.0, 1e-6, "overlay alpha");
    close(RED_OVERLAY[0], 1.0, 1e-6, "overlay red");
    // Full damage: hurtTime 10, walkAnimation setSpeed 1.5.
    let world = FakeWorld::floor(63, 6);
    let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    for _ in 0..3 {
        p.tick(&world);
    }
    let hurt = p.living.hurt(2.0, false);
    assert!(hurt.applied > 0.0);
    assert_eq!(p.living.hurt_time, 10);
    assert_eq!(p.living.hurt_duration, 10);
    close(p.living.walk_animation.speed(), 1.5, 1e-6, "walk kick");
}

#[test]
fn death_fall_curve() {
    // fall = min(1, sqrt((deathTime-1)/20*1.6)).
    close(death_fall(1.0), 0.0, 1e-6, "fall start");
    close(death_fall(6.0), 0.6324555, 1e-5, "fall mid");
    close(death_fall(13.5), 1.0, 1e-6, "fall capped");
    close(death_fall(20.0), 1.0, 1e-6, "fall end");
    // deathTime ticks while dead/dying, resets on respawn.
    let world = FakeWorld::floor(63, 6);
    let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    p.living.health = 0.0;
    p.tick(&world);
    assert!(p.living.death_time >= 1);
    let before = p.living.death_time;
    p.living.tick_death();
    assert_eq!(p.living.death_time, before + 1);
    p.respawn(Vec3::new(0.5, 64.0, 0.5), false);
    assert_eq!(p.living.death_time, 0);
    assert_eq!(p.living.entity.pose, Pose::Standing);
    let _ = Input::EMPTY;
}
