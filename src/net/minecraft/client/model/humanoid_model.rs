//! Partial port of `net/minecraft/client/model/HumanoidModel`
//! — G7, TESTED_PARTIAL (tests/g7_model_hand.rs).
//!
//! Decompiled individually 2026-12-31. Mesh definition
//! (head/hat/body/arms/legs, texOffs, boxes, offsets),
//! setupAnim walk swing, EMPTY/ITEM arm poses, WHACK
//! attack animation, crouch pose and idle arm bob are
//! transcribed. G11: setupSwimAnimation exact (26-unit
//! swim cycle over walkAnimationPos, quadratic arm
//! update, leg flutter 0.3*cos(pos/3), head rotLerp to
//! -PI/4 by swimAmount; swinging arm excluded from the
//! swim lerp, spear arm pose has no starter source).
//! Passenger/spyglass/bow/crossbow/spear/shield poses
//! deferred. speedValue is supplied by the caller
//! (render-state value; starter player 1).

use super::animation_utils::bob_model_part;
use super::geom::builders::cube_deformation::CubeDeformation;
use super::geom::builders::cube_list_builder::CubeListBuilder;
use super::geom::model_part::{Cube, ModelPart};
use super::geom::part_pose::PartPose;
use crate::platform::render_math::PoseStack;
use std::f32::consts::PI;

pub const OVERLAY_SCALE: f32 = 0.25;
pub const HAT_OVERLAY_SCALE: f32 = 0.5;
const DUCK_WALK_ROTATION: f32 = 0.005;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArmPose {
    #[default]
    Empty,
    Item,
}

#[derive(Clone, Copy, Debug)]
pub struct HumanoidAnimState {
    /// Head pitch/yaw relative to body, degrees.
    pub x_rot_deg: f32,
    pub y_rot_deg: f32,
    pub walk_animation_pos: f32,
    pub walk_animation_speed: f32,
    pub speed_value: f32,
    pub is_crouching: bool,
    pub age_in_ticks: f32,
    pub right_arm_pose: ArmPose,
    pub left_arm_pose: ArmPose,
    /// Swing animation 0..1, 0 = no swing.
    pub swing_animation: f32,
    pub swing_left_arm: bool,
    /// G11 OG state.swimAmount 0..1 (getSwimAmount).
    pub swim_amount: f32,
    /// G11 OG state.isUsingItem (no starter item has a
    /// use duration; false in play, stated).
    pub is_using_item: bool,
}

impl Default for HumanoidAnimState {
    fn default() -> Self {
        Self {
            x_rot_deg: 0.0,
            y_rot_deg: 0.0,
            walk_animation_pos: 0.0,
            walk_animation_speed: 0.0,
            speed_value: 1.0,
            is_crouching: false,
            age_in_ticks: 0.0,
            right_arm_pose: ArmPose::Empty,
            left_arm_pose: ArmPose::Empty,
            swing_animation: 0.0,
            swing_left_arm: false,
            swim_amount: 0.0,
            is_using_item: false,
        }
    }
}

pub fn part_from_builder(
    builder: CubeListBuilder,
    pose: PartPose,
    children: Vec<(String, ModelPart)>,
) -> ModelPart {
    let cubes = builder
        .cubes
        .iter()
        .map(|def| Cube::from_definition(def, 64.0, 64.0))
        .collect();
    let mut part = ModelPart::new(cubes, children);
    part.set_initial_pose(pose);
    part.load_pose(pose);
    part
}

/// OG HumanoidModel.createMesh(g, yOffset) root part.
pub fn create_mesh(g: CubeDeformation, y_offset: f32) -> ModelPart {
    let hat = part_from_builder(
        CubeListBuilder::create().tex_offs(32, 0).add_box(
            -4.0,
            -8.0,
            -4.0,
            8.0,
            8.0,
            8.0,
            g.extend(HAT_OVERLAY_SCALE),
        ),
        PartPose::ZERO,
        Vec::new(),
    );
    let head = part_from_builder(
        CubeListBuilder::create()
            .tex_offs(0, 0)
            .add_box(-4.0, -8.0, -4.0, 8.0, 8.0, 8.0, g),
        PartPose::offset(0.0, y_offset, 0.0),
        vec![("hat".to_string(), hat)],
    );
    let body = part_from_builder(
        CubeListBuilder::create()
            .tex_offs(16, 16)
            .add_box(-4.0, 0.0, -2.0, 8.0, 12.0, 4.0, g),
        PartPose::offset(0.0, y_offset, 0.0),
        Vec::new(),
    );
    let right_arm = part_from_builder(
        CubeListBuilder::create()
            .tex_offs(40, 16)
            .add_box(-3.0, -2.0, -2.0, 4.0, 12.0, 4.0, g),
        PartPose::offset(-5.0, 2.0 + y_offset, 0.0),
        Vec::new(),
    );
    let left_arm = part_from_builder(
        CubeListBuilder::create()
            .tex_offs(40, 16)
            .mirror()
            .add_box(-1.0, -2.0, -2.0, 4.0, 12.0, 4.0, g),
        PartPose::offset(5.0, 2.0 + y_offset, 0.0),
        Vec::new(),
    );
    let right_leg = part_from_builder(
        CubeListBuilder::create()
            .tex_offs(0, 16)
            .add_box(-2.0, 0.0, -2.0, 4.0, 12.0, 4.0, g),
        PartPose::offset(-1.9, 12.0 + y_offset, 0.0),
        Vec::new(),
    );
    let left_leg = part_from_builder(
        CubeListBuilder::create()
            .tex_offs(0, 16)
            .mirror()
            .add_box(-2.0, 0.0, -2.0, 4.0, 12.0, 4.0, g),
        PartPose::offset(1.9, 12.0 + y_offset, 0.0),
        Vec::new(),
    );
    ModelPart::new(
        Vec::new(),
        vec![
            ("head".to_string(), head),
            ("body".to_string(), body),
            ("right_arm".to_string(), right_arm),
            ("left_arm".to_string(), left_arm),
            ("right_leg".to_string(), right_leg),
            ("left_leg".to_string(), left_leg),
        ],
    )
}

#[derive(Clone, Debug)]
pub struct HumanoidModel {
    pub root: ModelPart,
}

impl HumanoidModel {
    pub fn new(root: ModelPart) -> Self {
        Self { root }
    }

    pub fn head(&mut self) -> &mut ModelPart {
        self.root.get_child_mut("head")
    }
    pub fn body(&mut self) -> &mut ModelPart {
        self.root.get_child_mut("body")
    }
    pub fn right_arm(&mut self) -> &mut ModelPart {
        self.root.get_child_mut("right_arm")
    }
    pub fn left_arm(&mut self) -> &mut ModelPart {
        self.root.get_child_mut("left_arm")
    }
    pub fn right_leg(&mut self) -> &mut ModelPart {
        self.root.get_child_mut("right_leg")
    }
    pub fn left_leg(&mut self) -> &mut ModelPart {
        self.root.get_child_mut("left_leg")
    }

    fn reset_all(&mut self) {
        fn reset(part: &mut ModelPart) {
            part.reset_pose();
            for (_, child) in &mut part.children {
                reset(child);
            }
        }
        reset(&mut self.root);
    }

    /// OG setupAnim subset (see module docs). Parts reset
    /// to initial pose first, as OG render-state setup
    /// does via EntityModel.setupAnim reset.
    pub fn setup_anim(&mut self, state: &HumanoidAnimState) {
        self.reset_all();
        let head_x = state.x_rot_deg * (PI / 180.0);
        let head_y = state.y_rot_deg * (PI / 180.0);
        {
            let head = self.head();
            head.x_rot = head_x;
            head.y_rot = head_y;
        }
        let pos = state.walk_animation_pos;
        let speed = state.walk_animation_speed;
        let speed_value = if state.speed_value == 0.0 {
            1.0
        } else {
            state.speed_value
        };
        self.right_arm().x_rot = (pos * 0.6662 + PI).cos() * 2.0 * speed * 0.5 / speed_value;
        self.left_arm().x_rot = (pos * 0.6662).cos() * 2.0 * speed * 0.5 / speed_value;
        self.right_leg().x_rot = (pos * 0.6662).cos() * 1.4 * speed / speed_value;
        self.left_leg().x_rot = (pos * 0.6662 + PI).cos() * 1.4 * speed / speed_value;
        self.right_leg().y_rot = DUCK_WALK_ROTATION;
        self.left_leg().y_rot = -DUCK_WALK_ROTATION;
        self.right_leg().z_rot = DUCK_WALK_ROTATION;
        self.left_leg().z_rot = -DUCK_WALK_ROTATION;

        // Arm poses (EMPTY / ITEM subset).
        match state.right_arm_pose {
            ArmPose::Empty => self.right_arm().y_rot = 0.0,
            ArmPose::Item => {
                let arm = self.right_arm();
                arm.x_rot = arm.x_rot * 0.5 - PI / 10.0;
                arm.y_rot = 0.0;
            }
        }
        match state.left_arm_pose {
            ArmPose::Empty => self.left_arm().y_rot = 0.0,
            ArmPose::Item => {
                let arm = self.left_arm();
                arm.x_rot = arm.x_rot * 0.5 - PI / 10.0;
                arm.y_rot = 0.0;
            }
        }

        self.setup_attack_animation(state);

        if state.is_crouching {
            self.body().x_rot = 0.5;
            self.right_arm().x_rot += 0.4;
            self.left_arm().x_rot += 0.4;
            self.right_leg().z += 4.0;
            self.left_leg().z += 4.0;
            self.head().y += 4.2;
            self.body().y += 3.2;
            self.left_arm().y += 3.2;
            self.right_arm().y += 3.2;
        }

        bob_model_part(self.right_arm(), state.age_in_ticks, 1.0);
        bob_model_part(self.left_arm(), state.age_in_ticks, -1.0);

        // G11 OG: if (swimAmount > 0) setupSwimAnimation.
        if state.swim_amount > 0.0 {
            self.setup_swim_animation(state, pos, state.swim_amount);
        }
    }

    /// G11 OG HumanoidModel.setupSwimAnimation exact.
    /// Fall-flying head term deferred (no elytra in
    /// starter scope; head lerp applies as OG non-flying).
    fn setup_swim_animation(
        &mut self,
        state: &HumanoidAnimState,
        animation_pos: f32,
        swim_amount: f32,
    ) {
        self.head().x_rot = rot_lerp_rad(swim_amount, self.head().x_rot, -PI / 4.0);
        let swim_pos = animation_pos % 26.0;
        // Swinging arm excluded (OG currentSwing hand);
        // spear arm pose has no starter source.
        let right_swim = if state.swing_animation > 0.0 && !state.swing_left_arm {
            0.0
        } else {
            swim_amount
        };
        let left_swim = if state.swing_animation > 0.0 && state.swing_left_arm {
            0.0
        } else {
            swim_amount
        };
        if !state.is_using_item {
            if swim_pos < 14.0 {
                let quad = quadratic_arm_update(swim_pos) / quadratic_arm_update(14.0);
                self.left_arm().x_rot = rot_lerp_rad(left_swim, self.left_arm().x_rot, 0.0);
                self.right_arm().x_rot = lerp(right_swim, self.right_arm().x_rot, 0.0);
                self.left_arm().y_rot = rot_lerp_rad(left_swim, self.left_arm().y_rot, PI);
                self.right_arm().y_rot = lerp(right_swim, self.right_arm().y_rot, PI);
                self.left_arm().z_rot =
                    rot_lerp_rad(left_swim, self.left_arm().z_rot, PI + 1.8707964 * quad);
                self.right_arm().z_rot =
                    lerp(right_swim, self.right_arm().z_rot, PI - 1.8707964 * quad);
            } else if swim_pos < 22.0 {
                let internal = (swim_pos - 14.0) / 8.0;
                self.left_arm().x_rot =
                    rot_lerp_rad(left_swim, self.left_arm().x_rot, (PI / 2.0) * internal);
                self.right_arm().x_rot =
                    lerp(right_swim, self.right_arm().x_rot, (PI / 2.0) * internal);
                self.left_arm().y_rot = rot_lerp_rad(left_swim, self.left_arm().y_rot, PI);
                self.right_arm().y_rot = lerp(right_swim, self.right_arm().y_rot, PI);
                self.left_arm().z_rot = rot_lerp_rad(
                    left_swim,
                    self.left_arm().z_rot,
                    5.012389 - 1.8707964 * internal,
                );
                self.right_arm().z_rot = lerp(
                    right_swim,
                    self.right_arm().z_rot,
                    1.2707963 + 1.8707964 * internal,
                );
            } else if swim_pos < 26.0 {
                let internal = (swim_pos - 22.0) / 4.0;
                self.left_arm().x_rot = rot_lerp_rad(
                    left_swim,
                    self.left_arm().x_rot,
                    PI / 2.0 - (PI / 2.0) * internal,
                );
                self.right_arm().x_rot = lerp(
                    right_swim,
                    self.right_arm().x_rot,
                    PI / 2.0 - (PI / 2.0) * internal,
                );
                self.left_arm().y_rot = rot_lerp_rad(left_swim, self.left_arm().y_rot, PI);
                self.right_arm().y_rot = lerp(right_swim, self.right_arm().y_rot, PI);
                self.left_arm().z_rot = rot_lerp_rad(left_swim, self.left_arm().z_rot, PI);
                self.right_arm().z_rot = lerp(right_swim, self.right_arm().z_rot, PI);
            }
        }
        // Leg flutter: amplitude 0.3, slowdown 1/3.
        self.left_leg().x_rot = lerp(
            swim_amount,
            self.left_leg().x_rot,
            0.3 * (animation_pos * 0.33333334 + PI).cos(),
        );
        self.right_leg().x_rot = lerp(
            swim_amount,
            self.right_leg().x_rot,
            0.3 * (animation_pos * 0.33333334).cos(),
        );
    }

    fn setup_attack_animation(&mut self, state: &HumanoidAnimState) {
        let swing = state.swing_animation;
        if swing <= 0.0 {
            return;
        }
        let mut body_y_rot = (swing.sqrt() * PI * 2.0).sin() * 0.2;
        if state.swing_left_arm {
            body_y_rot *= -1.0;
        }
        self.body().y_rot = body_y_rot;
        // ageScale 1 (adult starter player).
        self.right_arm().z = body_y_rot.sin() * 5.0;
        self.right_arm().x = -body_y_rot.cos() * 5.0;
        self.left_arm().z = -body_y_rot.sin() * 5.0;
        self.left_arm().x = body_y_rot.cos() * 5.0;
        self.right_arm().y_rot += body_y_rot;
        self.left_arm().y_rot += body_y_rot;
        self.left_arm().x_rot += body_y_rot;
        // WHACK (SwingAnimation.DEFAULT).
        let aa = (ease_out_quart(swing) * PI).sin();
        let head_x = self.head().x_rot;
        let bb = (swing * PI).sin() * -(head_x - 0.7) * 0.75;
        let arm = if state.swing_left_arm {
            self.left_arm()
        } else {
            self.right_arm()
        };
        arm.x_rot -= aa * 1.2 + bb;
        arm.y_rot += body_y_rot * 2.0;
        arm.z_rot += (swing * PI).sin() * -0.4;
    }

    pub fn translate_to_hand(&self, left_arm: bool, pose_stack: &mut PoseStack) {
        self.root.translate_and_rotate(pose_stack);
        let arm = self
            .root
            .get_child(if left_arm { "left_arm" } else { "right_arm" });
        arm.translate_and_rotate(pose_stack);
    }
}

fn lerp(alpha: f32, from: f32, to: f32) -> f32 {
    from + (to - from) * alpha
}

/// Mth.rotLerpRad: from + wrapRadians(to-from)*alpha.
fn rot_lerp_rad(alpha: f32, from: f32, to: f32) -> f32 {
    let mut delta = (to - from) % (2.0 * PI);
    if delta >= PI {
        delta -= 2.0 * PI;
    }
    if delta < -PI {
        delta += 2.0 * PI;
    }
    from + delta * alpha
}

/// OG HumanoidModel.quadraticArmUpdate: -65x + x^2.
fn quadratic_arm_update(x: f32) -> f32 {
    -65.0 * x + x * x
}

/// Ease.outQuart: 1 - square(square(1-x)).
pub fn ease_out_quart(x: f32) -> f32 {
    let inv = 1.0 - x;
    1.0 - (inv * inv) * (inv * inv)
}
