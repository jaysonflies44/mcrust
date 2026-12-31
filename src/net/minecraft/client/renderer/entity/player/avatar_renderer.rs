//! Partial port of
//! `net/minecraft/client/renderer/entity/player/AvatarRenderer`
//! — G7, TESTED_PARTIAL (tests/g7_model_hand.rs).
//!
//! Decompiled individually 2026-12-31: slim/wide model
//! choice, shadow radius 0.5, scale 0.9375 (in
//! LivingEntityRenderer pose), crouch render offset,
//! arm pose EMPTY/ITEM for ordinary held items (special
//! poses deferred), submitHand arm reset (in PlayerModel).
//! McRust default skin is wide Steve (runtime texture);
//! slim geometry implemented, selected only with a slim
//! skin. Cape/ears/name display deferred.

use crate::net::minecraft::client::model::humanoid_model::{ArmPose, HumanoidAnimState};
use crate::net::minecraft::client::model::player::player_model::PlayerModel;
use crate::net::minecraft::client::renderer::entity::living_entity_renderer::{
    entity_pose_anim, EntityAnimPose, RED_OVERLAY,
};
use crate::platform::render_math::{DynamicQuad, PoseStack};

pub const WIDE_SKIN_TEXTURE: &str = "entity/player/wide/steve";
pub const SLIM_SKIN_TEXTURE: &str = "entity/player/slim/steve";

#[derive(Clone, Copy, Debug)]
pub struct AvatarRenderState {
    pub position: [f32; 3],
    pub body_rot_deg: f32,
    pub head_yaw_deg: f32,
    pub head_pitch_deg: f32,
    pub walk_pos: f32,
    pub walk_speed: f32,
    pub crouching: bool,
    pub age_in_ticks: f32,
    pub swing_animation: f32,
    pub swing_left_arm: bool,
    pub main_hand_empty: bool,
    pub off_hand_empty: bool,
    pub spectator: bool,
    pub model_parts: [bool; 7],
    /// G11 swim/death/hurt animation state.
    pub swim_amount: f32,
    pub in_water: bool,
    pub visually_swimming: bool,
    /// Render-state deathTime (0 = alive).
    pub death_time: f32,
    pub has_red_overlay: bool,
}

impl Default for AvatarRenderState {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            body_rot_deg: 0.0,
            head_yaw_deg: 0.0,
            head_pitch_deg: 0.0,
            walk_pos: 0.0,
            walk_speed: 0.0,
            crouching: false,
            age_in_ticks: 0.0,
            swing_animation: 0.0,
            swing_left_arm: false,
            main_hand_empty: true,
            off_hand_empty: true,
            spectator: false,
            model_parts: [true; 7],
            swim_amount: 0.0,
            in_water: false,
            visually_swimming: false,
            death_time: 0.0,
            has_red_overlay: false,
        }
    }
}

pub struct AvatarRenderer {
    pub model: PlayerModel,
    pub slim: bool,
}

impl AvatarRenderer {
    pub fn new(slim: bool) -> Self {
        Self {
            model: PlayerModel::new(slim),
            slim,
        }
    }

    pub fn skin_texture(&self) -> &'static str {
        if self.slim {
            SLIM_SKIN_TEXTURE
        } else {
            WIDE_SKIN_TEXTURE
        }
    }

    /// Setup anim + entity pose; returns the pose so the
    /// caller can place third-person held items in it.
    pub fn setup(&mut self, state: &AvatarRenderState) -> PoseStack {
        let anim = HumanoidAnimState {
            x_rot_deg: state.head_pitch_deg,
            y_rot_deg: state.head_yaw_deg,
            walk_animation_pos: state.walk_pos,
            walk_animation_speed: state.walk_speed,
            speed_value: 1.0,
            is_crouching: state.crouching,
            age_in_ticks: state.age_in_ticks,
            right_arm_pose: if state.main_hand_empty {
                ArmPose::Empty
            } else {
                ArmPose::Item
            },
            left_arm_pose: if state.off_hand_empty {
                ArmPose::Empty
            } else {
                ArmPose::Item
            },
            swing_animation: state.swing_animation,
            swing_left_arm: state.swing_left_arm,
            swim_amount: state.swim_amount,
            is_using_item: false,
        };
        self.model
            .setup_anim(&anim, state.spectator, state.model_parts);
        entity_pose_anim(
            state.position,
            state.body_rot_deg,
            state.crouching,
            1.0,
            &EntityAnimPose {
                death_time: state.death_time,
                swim_amount: state.swim_amount,
                x_rot_deg: state.head_pitch_deg,
                in_water: state.in_water,
                visually_swimming: state.visually_swimming,
            },
        )
    }

    pub fn render_quads(
        &mut self,
        state: &AvatarRenderState,
        light: [f32; 2],
        out: &mut Vec<DynamicQuad>,
    ) -> PoseStack {
        let mut pose = self.setup(state);
        let texture = self.skin_texture();
        let start = out.len();
        self.model.render_quads(&mut pose, texture, light, out);
        if state.has_red_overlay {
            // G11 OverlayTexture red row mix on the model
            // quads (held item keeps NO_OVERLAY, OG).
            for quad in &mut out[start..] {
                quad.overlay = RED_OVERLAY;
            }
        }
        pose
    }
}
