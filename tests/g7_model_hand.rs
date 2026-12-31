//! G7 player model + first-person hand tests.

use mcrust::net::minecraft::client::camera::{Camera, DETACHED_DISTANCE};
use mcrust::net::minecraft::client::camera_type::CameraType;
use mcrust::net::minecraft::client::model::humanoid_model::{ArmPose, HumanoidAnimState};
use mcrust::net::minecraft::client::model::player::player_model::PlayerModel;
use mcrust::net::minecraft::client::player::first_person_hands_and_items::FirstPersonHandsAndItems;
use mcrust::net::minecraft::client::renderer::entity::layers::item_in_hand_layer::item_in_hand_pose;
use mcrust::net::minecraft::client::renderer::entity::player::avatar_renderer::{
    AvatarRenderState, AvatarRenderer, SLIM_SKIN_TEXTURE, WIDE_SKIN_TEXTURE,
};
use mcrust::net::minecraft::client::renderer::feature::shadow_feature_renderer::{
    lightmap_brightness, shadow_quads, ShadowWorld,
};
use mcrust::net::minecraft::client::renderer::first_person_hands_and_items_renderer::{
    empty_arm_quads, held_item_pose, HandRenderState, HAND_FOV_DEG,
};
use mcrust::net::minecraft::client::resources::model::cuboid::item_transform::ItemTransform;
use mcrust::net::minecraft::client::resources::model::cuboid::item_transforms::ItemTransforms;
use mcrust::net::minecraft::world::entity::walk_animation_state::WalkAnimationState;
use mcrust::net::minecraft::world::item::item_stack::ItemStack;
use mcrust::net::minecraft::world::phys::vec3::Vec3;
use mcrust::platform::render_math::PoseStack;

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

#[test]
fn player_model_wide_slim_overlay_uv() {
    for slim in [false, true] {
        let mut model = PlayerModel::new(slim);
        model.setup_anim(&HumanoidAnimState::default(), false, [true; 7]);
        let mut quads = Vec::new();
        let mut pose = PoseStack::new();
        model.render_quads(
            &mut pose,
            "entity/player/wide/steve",
            [0.0, 1.0],
            &mut quads,
        );
        // 12 boxes (6 base + hat/jacket/sleeves/pants) * 6 faces.
        assert_eq!(quads.len(), 72, "slim={slim}");
        assert!(quads
            .iter()
            .all(|q| q.texture == "entity/player/wide/steve"));
        assert!(quads
            .iter()
            .flat_map(|q| q.vertices)
            .all(|v| (0.0..=1.0).contains(&v.uv[0]) && (0.0..=1.0).contains(&v.uv[1])));
    }
    // Slim arms are 3 wide, wide arms 4 wide.
    let wide = PlayerModel::new(false);
    let slim = PlayerModel::new(true);
    let arm_width = |m: &PlayerModel| {
        let arm = m.humanoid.root.get_child("right_arm");
        arm.cubes[0].max_x - arm.cubes[0].min_x
    };
    assert_eq!(arm_width(&wide), 4.0);
    assert_eq!(arm_width(&slim), 3.0);
    // Spectator hides body parts, head remains.
    let mut model = PlayerModel::new(false);
    model.setup_anim(&HumanoidAnimState::default(), true, [true; 7]);
    let mut quads = Vec::new();
    model.render_quads(&mut PoseStack::new(), "t", [0.0; 2], &mut quads);
    assert_eq!(quads.len(), 12); // head + hat
                                 // Model-part toggles hide overlays.
    let mut model = PlayerModel::new(false);
    model.setup_anim(&HumanoidAnimState::default(), false, [false; 7]);
    let mut quads = Vec::new();
    model.render_quads(&mut PoseStack::new(), "t", [0.0; 2], &mut quads);
    assert_eq!(quads.len(), 36); // base only
}

#[test]
fn humanoid_walk_sneak_attack_head() {
    let mut model = PlayerModel::new(false);
    let state = HumanoidAnimState {
        x_rot_deg: 30.0,
        y_rot_deg: -45.0,
        walk_animation_pos: 1.0,
        walk_animation_speed: 1.0,
        right_arm_pose: ArmPose::Empty,
        left_arm_pose: ArmPose::Item,
        ..Default::default()
    };
    model.setup_anim(&state, false, [true; 7]);
    let head = model.humanoid.root.get_child("head");
    assert!(approx(head.x_rot, 30.0f32.to_radians()));
    assert!(approx(head.y_rot, (-45.0f32).to_radians()));
    let right_leg = model.humanoid.root.get_child("right_leg").x_rot;
    let left_leg = model.humanoid.root.get_child("left_leg").x_rot;
    assert!(right_leg * left_leg < 0.0, "legs swing opposite");
    // Crouch pose.
    let state = HumanoidAnimState {
        is_crouching: true,
        ..Default::default()
    };
    model.setup_anim(&state, false, [true; 7]);
    assert!(approx(model.humanoid.root.get_child("body").x_rot, 0.5));
    assert!(approx(model.humanoid.root.get_child("head").y, 4.2));
    // Attack swing moves right arm.
    let rest = {
        model.setup_anim(&HumanoidAnimState::default(), false, [true; 7]);
        model.humanoid.root.get_child("right_arm").x_rot
    };
    let state = HumanoidAnimState {
        swing_animation: 0.5,
        ..Default::default()
    };
    model.setup_anim(&state, false, [true; 7]);
    assert!((model.humanoid.root.get_child("right_arm").x_rot - rest).abs() > 0.1);
}

#[test]
fn avatar_renderer_and_shadow() {
    let mut avatar = AvatarRenderer::new(false);
    assert_eq!(avatar.skin_texture(), WIDE_SKIN_TEXTURE);
    assert_eq!(AvatarRenderer::new(true).skin_texture(), SLIM_SKIN_TEXTURE);
    let state = AvatarRenderState {
        position: [10.0, 64.0, 10.0],
        walk_pos: 2.0,
        walk_speed: 0.8,
        ..Default::default()
    };
    let mut quads = Vec::new();
    let pose = avatar.render_quads(&state, [0.0, 240.0 / 255.0], &mut quads);
    assert_eq!(quads.len(), 72);
    // Held item pose builds inside entity pose.
    let item_pose = item_in_hand_pose(&mut avatar.model, &pose, false);
    let _ = item_pose.last();
    // Shadow over a full cube at feet.
    struct Flat;
    impl ShadowWorld for Flat {
        fn is_full_cube(&self, _x: i32, y: i32, _z: i32) -> bool {
            y == 63
        }
        fn raw_brightness(&self, _x: i32, _y: i32, _z: i32) -> i32 {
            15
        }
    }
    let shadow = shadow_quads(&Flat, [10.5, 64.0, 10.5], [10.5, 65.6, 14.5], 0.5, 1.0);
    assert!(!shadow.is_empty());
    assert!(shadow
        .iter()
        .all(|q| q.texture == "misc/shadow" && !q.depth_write));
    assert!(shadow
        .iter()
        .flat_map(|q| q.vertices)
        .all(|v| v.color[3] > 0.0 && v.color[3] <= 1.0));
    // Far away: pow <= 0, no shadow.
    assert!(shadow_quads(&Flat, [10.5, 64.0, 10.5], [100.0, 64.0, 100.0], 0.5, 1.0).is_empty());
    assert!(approx(lightmap_brightness(15), 1.0));
    assert_eq!(lightmap_brightness(0), 0.0);
}

#[test]
fn hand_equip_swing_and_fov() {
    assert_eq!(HAND_FOV_DEG, 70.0);
    let mut hands = FirstPersonHandsAndItems::new();
    let log = ItemStack::new(10, 1);
    // Equip from empty: visible swaps below 0.1 on the
    // first tick, then height rises 0.4/tick.
    hands.tick(log, ItemStack::EMPTY, false, 1.0);
    assert_eq!(hands.main_hand_item, log);
    assert!(approx(hands.main_hand_height, 0.0));
    hands.tick(log, ItemStack::EMPTY, false, 1.0);
    assert!(approx(hands.main_hand_height, 0.4));
    hands.tick(log, ItemStack::EMPTY, false, 1.0);
    assert!(approx(hands.main_hand_height, 0.8));
    hands.tick(log, ItemStack::EMPTY, false, 1.0);
    assert!(approx(hands.main_hand_height, 1.0));
    assert!(approx(hands.main_inverse_arm_height(1.0), 0.0));
    // Swap to another item: lowers first, swaps below 0.1.
    let grass = ItemStack::new(11, 1);
    hands.tick(grass, ItemStack::EMPTY, false, 1.0);
    assert_eq!(hands.main_hand_item, log);
    hands.tick(grass, ItemStack::EMPTY, false, 1.0);
    hands.tick(grass, ItemStack::EMPTY, false, 1.0);
    assert_eq!(hands.main_hand_item, grass);
    // itemUsed resets height (equip dip).
    hands.item_used(false);
    assert_eq!(hands.main_hand_height, 0.0);
    // Hands busy lowers both.
    hands.tick(grass, log, false, 1.0);
    hands.tick(grass, log, true, 1.0);
    assert!(hands.main_hand_height < 0.4);
    // Empty arm quads only for empty main hand.
    let mut model = PlayerModel::new(false);
    let state = HandRenderState::default();
    let mut quads = Vec::new();
    empty_arm_quads(&mut model, &state, WIDE_SKIN_TEXTURE, [0.0; 2], &mut quads);
    assert_eq!(quads.len(), 12); // arm + sleeve
    let state = HandRenderState {
        main_empty: false,
        ..Default::default()
    };
    let mut quads = Vec::new();
    empty_arm_quads(&mut model, &state, WIDE_SKIN_TEXTURE, [0.0; 2], &mut quads);
    assert!(quads.is_empty());
    // Held pose differs while swinging.
    let rest = held_item_pose(&HandRenderState::default(), false).last().0;
    let swing = held_item_pose(
        &HandRenderState {
            attack: 0.5,
            ..Default::default()
        },
        false,
    )
    .last()
    .0;
    assert_ne!(rest, swing);
}

#[test]
fn item_transform_display_contexts() {
    // block/block firstperson_righthand: rot [0,45,0] scale 0.40.
    let t = ItemTransform::from_json_values([0.0, 45.0, 0.0], [0.0, 0.0, 0.0], [0.4, 0.4, 0.4]);
    let mut pose = PoseStack::new();
    t.apply(false, &mut pose);
    let origin = pose.last().transform_point([0.5, 0.5, 0.5]);
    assert!(origin.iter().all(|v| approx(*v, 0.0)), "{origin:?}");
    // NO_TRANSFORM only centres.
    let mut pose = PoseStack::new();
    ItemTransform::NO_TRANSFORM.apply(false, &mut pose);
    assert_eq!(pose.last().transform_point([0.5, 0.5, 0.5]), [0.0; 3]);
    // Translation clamp/scale from deserializer.
    let t = ItemTransform::from_json_values([0.0; 3], [1600.0, 16.0, 0.0], [9.0, 1.0, 1.0]);
    assert_eq!(t.translation, [5.0, 1.0, 0.0]);
    assert_eq!(t.scale[0], 4.0);
    let transforms = ItemTransforms::NO_TRANSFORMS;
    assert_eq!(
        transforms.get_transform("on_shelf"),
        ItemTransform::NO_TRANSFORM
    );
    assert_eq!(
        transforms.get_transform("bogus"),
        ItemTransform::NO_TRANSFORM
    );
}

#[test]
fn camera_detached_and_walk_state() {
    assert_eq!(DETACHED_DISTANCE, 4.0);
    let eye = [0.0, 64.0, 0.0];
    let first = Camera::detached(eye, 0.0, 0.0, 70.0, CameraType::FirstPerson, 4.0);
    assert_eq!(first.pos, eye);
    // Third back: 4 blocks behind (north when facing south).
    let back = Camera::detached(eye, 0.0, 0.0, 70.0, CameraType::ThirdPersonBack, 4.0);
    assert!(approx(back.pos[2], -4.0));
    // Third front mirrors.
    let front = Camera::detached(eye, 0.0, 10.0, 70.0, CameraType::ThirdPersonFront, 4.0);
    assert!(approx(front.yaw_deg, 180.0) && approx(front.pitch_deg, -10.0));
    assert!(front.pos[2] > 3.0);
    // Max zoom stops before solid.
    let zoom = Camera::max_zoom(
        eye,
        0.0,
        0.0,
        CameraType::ThirdPersonBack,
        4.0,
        &|_x, _y, z| z < -2,
    );
    assert!(zoom <= 2.05 && zoom > 1.9, "{zoom}");
    // Walk animation state.
    let mut walk = WalkAnimationState::new();
    walk.update(1.0, 0.4, 1.0);
    assert!(approx(walk.speed(), 0.4));
    assert!(walk.is_moving());
    walk.stop();
    assert_eq!(walk.speed(), 0.0);
    // Living swing timing (duration 6).
    let mut living = mcrust::net::minecraft::world::entity::living_entity::LivingEntity::new(
        mcrust::net::minecraft::world::entity::entity::Entity::new(
            Vec3::new(0.0, 64.0, 0.0),
            0.6,
            1.8,
            1.62,
        ),
        0.1,
    );
    assert!(living.swing(false));
    for _ in 0..3 {
        living.tick_animation(Vec3::new(0.0, 64.0, 0.0));
    }
    assert!(living.get_swing_animation(0.0) > 0.0);
    assert!(!living.swing(false) || living.swing_ticks > 3);
}
