//! Partial port of
//! `net/minecraft/client/renderer/FirstPersonHandsAndItemsRenderer`
//! — G7, TESTED_PARTIAL (tests/g7_model_hand.rs).
//!
//! Decompiled individually 2026-12-31. Starter subset:
//! empty main-hand arm, ordinary held block/item in main
//! and off hand, WHACK swing, equip inverse height, view
//! bob subset (rotate X/Y by (viewRot - bob) * 0.1; full
//! bobbing is G11). Map/crossbow/bow/eat/brush/shield/
//! spear/scoping transforms deferred. Hand projection is
//! the separate OG hudFov 70 (Camera.BASE_HUD_FOV); the
//! renderer clears depth before drawing the hand.
//!
//! Item quads come from the caller (SectionCompiler
//! item_model_quads with the display transform applied
//! inside the pose this module builds), so this module
//! only owns pose math + arm quads.

use crate::net::minecraft::client::model::player::player_model::PlayerModel;
use crate::platform::render_math::{DynamicQuad, PoseStack};
use std::f32::consts::PI;

pub const HAND_FOV_DEG: f32 = 70.0;

#[derive(Clone, Copy, Debug)]
pub struct HandRenderState {
    pub attack: f32,
    pub attack_off_hand: bool,
    pub view_x_rot: f32,
    pub view_y_rot: f32,
    pub x_bob: f32,
    pub y_bob: f32,
    pub main_inverse_height: f32,
    pub off_inverse_height: f32,
    pub main_empty: bool,
    pub off_empty: bool,
    pub show_sleeves: [bool; 2], // [left, right]
}

impl Default for HandRenderState {
    fn default() -> Self {
        Self {
            attack: 0.0,
            attack_off_hand: false,
            view_x_rot: 0.0,
            view_y_rot: 0.0,
            x_bob: 0.0,
            y_bob: 0.0,
            main_inverse_height: 0.0,
            off_inverse_height: 0.0,
            main_empty: true,
            off_empty: true,
            show_sleeves: [true, true],
        }
    }
}

fn invert(left_arm: bool) -> f32 {
    if left_arm {
        -1.0
    } else {
        1.0
    }
}

/// OG positionArmPreSwing.
pub fn position_arm_pre_swing(
    pose: &mut PoseStack,
    inverse_arm_height: f32,
    attack: f32,
    left_arm: bool,
) {
    let invert = invert(left_arm);
    let sqrt_attack = attack.sqrt();
    let x_swing = -0.3 * (sqrt_attack * PI).sin();
    let y_swing = 0.4 * (sqrt_attack * PI * 2.0).sin();
    let z_swing = -0.4 * (attack * PI).sin();
    pose.translate(
        invert * (x_swing + 0.64000005),
        y_swing - 0.6 + inverse_arm_height * -0.6,
        z_swing - 0.71999997,
    );
    pose.rotate_y_deg(invert * 45.0);
}

/// OG applyArmSwing (WHACK) + submitPlayerArm tail.
pub fn submit_player_arm_pose(
    pose: &mut PoseStack,
    inverse_arm_height: f32,
    attack: f32,
    left_arm: bool,
) {
    let invert = invert(left_arm);
    position_arm_pre_swing(pose, inverse_arm_height, attack, left_arm);
    if attack > 0.0 {
        let y_swing_rotation = (attack.sqrt() * PI).sin();
        let z_swing_rotation = (attack * attack * PI).sin();
        pose.rotate_y_deg(invert * y_swing_rotation * 70.0);
        pose.rotate_z_deg(invert * z_swing_rotation * -20.0);
    }
    pose.translate(-invert, 3.6, 3.5);
    pose.rotate_z_deg(invert * 120.0);
    pose.rotate_x_deg(200.0);
    pose.rotate_y_deg(invert * -135.0);
    pose.translate(invert * 5.6, 0.0, 0.0);
}

/// OG applyItemArmTransform.
pub fn apply_item_arm_transform(pose: &mut PoseStack, left_arm: bool, inverse_arm_height: f32) {
    pose.translate(
        invert(left_arm) * 0.56,
        -0.52 + inverse_arm_height * -0.6,
        -0.72,
    );
}

/// OG swingArmWithItem + applyItemArmAttackTransform.
pub fn swing_arm_with_item(pose: &mut PoseStack, attack: f32, left_arm: bool) {
    let invert = invert(left_arm);
    let x_swing = -0.4 * (attack.sqrt() * PI).sin();
    let y_swing = 0.2 * (attack.sqrt() * PI * 2.0).sin();
    let z_swing = -0.2 * (attack * PI).sin();
    pose.translate(invert * x_swing, y_swing, z_swing);
    let y_swing_rotation = (attack * attack * PI).sin();
    pose.rotate_y_deg(invert * (45.0 + y_swing_rotation * -20.0));
    let xz_swing_rotation = (attack.sqrt() * PI).sin();
    pose.rotate_z_deg(invert * xz_swing_rotation * -20.0);
    pose.rotate_x_deg(xz_swing_rotation * -80.0);
    pose.rotate_y_deg(invert * -45.0);
}

/// Pose for one held item (before its display transform):
/// view-bob subset, item arm transform, swing if this
/// hand is attacking. `off_hand` selects the left arm
/// (main arm right, starter).
pub fn held_item_pose(state: &HandRenderState, off_hand: bool) -> PoseStack {
    let mut pose = PoseStack::new();
    pose.rotate_x_deg((state.view_x_rot - state.x_bob) * 0.1);
    pose.rotate_y_deg((state.view_y_rot - state.y_bob) * 0.1);
    let inverse = if off_hand {
        state.off_inverse_height
    } else {
        state.main_inverse_height
    };
    apply_item_arm_transform(&mut pose, off_hand, inverse);
    if state.attack > 0.0 && state.attack_off_hand == off_hand {
        swing_arm_with_item(&mut pose, state.attack, off_hand);
    } else if !off_hand || state.attack > 0.0 {
        // OG applyItemSwingAnimation only transforms the
        // attacking hand; the attack transform's rest pose
        // (45/-45) is part of swingArmWithItem, applied
        // with attack 0 for the main hand rest orientation
        // only when swinging. At rest OG leaves the item
        // arm transform unrotated.
    }
    pose
}

/// Empty main-hand arm quads (offhand empty arm is not
/// rendered in OG).
pub fn empty_arm_quads(
    model: &mut PlayerModel,
    state: &HandRenderState,
    skin_texture: &str,
    light: [f32; 2],
    out: &mut Vec<DynamicQuad>,
) {
    if !state.main_empty {
        return;
    }
    let mut pose = PoseStack::new();
    pose.rotate_x_deg((state.view_x_rot - state.x_bob) * 0.1);
    pose.rotate_y_deg((state.view_y_rot - state.y_bob) * 0.1);
    let attack = if state.attack_off_hand {
        0.0
    } else {
        state.attack
    };
    submit_player_arm_pose(&mut pose, state.main_inverse_height, attack, false);
    model.render_hand_quads(
        false,
        state.show_sleeves[1],
        &mut pose,
        skin_texture,
        light,
        out,
    );
}
