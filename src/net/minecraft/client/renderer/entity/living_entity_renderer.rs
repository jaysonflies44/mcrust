//! Partial port of
//! `net/minecraft/client/renderer/entity/LivingEntityRenderer`
//! entity transform — G7, TESTED_PARTIAL
//! (tests/g7_model_hand.rs).
//!
//! Decompiled individually 2026-12-31 (via AvatarRenderer
//! / EntityRenderer chain): render pose = translate to
//! entity position, scale entity scale, rotate Y
//! (180 - bodyRot), scale (-1,-1,1), avatar scale 0.9375
//! (AvatarRenderer.scale), translate (0,-1.501,0), crouch
//! offset scale * -2/16 on Y.
//!
//! G11 (decompiled individually): setupRotations death
//! fall (fall = min(1, sqrt((deathTime-1)/20*1.6)),
//! rotate Z fall*90 flip degrees), AvatarRenderer swim
//! rotation (rotate X lerp(swimAmount, 0, inWater ?
//! -90-xRot : -90), translate (0,-1,0.3) when visually
//! swimming), hasRedOverlay = hurtTime > 0 ||
//! deathTime > 0 with OverlayTexture red row ARGB
//! 0xB2FF0000. Fall-flying/sleeping/upside-down
//! rotations deferred (no starter source).

use crate::platform::render_math::PoseStack;

pub const AVATAR_SCALE: f32 = 0.9375;
pub const SHADOW_RADIUS: f32 = 0.5;
/// OG LivingEntityRenderer.getFlipDegrees.
pub const FLIP_DEGREES: f32 = 90.0;
/// OG OverlayTexture red row pixel 0xB2FF0000 as
/// [r, g, b, a] mix (alpha 178/255).
pub const RED_OVERLAY: [f32; 4] =
    crate::net::minecraft::client::renderer::texture::overlay_texture::RED_OVERLAY_MIX;

/// G11 OG extractRenderState hasRedOverlay.
pub fn has_red_overlay(hurt_time: i32, death_time: i32) -> bool {
    hurt_time > 0 || death_time > 0
}

/// G11 OG setupRotations death fall factor:
/// fall = (deathTime-1)/20*1.6, sqrt, capped 1.
/// `death_time` is the render-state value
/// (entity.deathTime + partialTicks, 0 when alive).
pub fn death_fall(death_time: f32) -> f32 {
    let fall = (death_time - 1.0) / 20.0 * 1.6;
    fall.sqrt().min(1.0)
}

/// G11 animation inputs for the entity pose.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EntityAnimPose {
    /// Render-state deathTime (0 = alive).
    pub death_time: f32,
    /// getSwimAmount(partial) 0..1.
    pub swim_amount: f32,
    /// Head pitch degrees (state.xRot).
    pub x_rot_deg: f32,
    pub in_water: bool,
    pub visually_swimming: bool,
}

pub fn entity_pose(
    position: [f32; 3],
    body_rot_deg: f32,
    crouching: bool,
    entity_scale: f32,
) -> PoseStack {
    entity_pose_anim(
        position,
        body_rot_deg,
        crouching,
        entity_scale,
        &EntityAnimPose::default(),
    )
}

/// OG LivingEntityRenderer.submit + AvatarRenderer
/// .setupRotations composition, in OG order: translate
/// (render offset incl. crouch), scale, setupRotations
/// (Y 180-bodyRot; death Z fall*90; else swim X lerp +
/// visually-swimming translate), scale(-1,-1,1), avatar
/// scale 0.9375, translate(0,-1.501,0). OG death takes
/// precedence over swim (else-if chain; Avatar swim
/// branch still calls super first — death inside super
/// wins over the swim X rotation only when swimAmount
/// is 0 in OG; here death wins outright, stated: a
/// corpse does not swim-rotate).
pub fn entity_pose_anim(
    position: [f32; 3],
    body_rot_deg: f32,
    crouching: bool,
    entity_scale: f32,
    anim: &EntityAnimPose,
) -> PoseStack {
    let mut pose = PoseStack::new();
    pose.translate(position[0], position[1], position[2]);
    if crouching {
        pose.translate(0.0, entity_scale * -2.0 / 16.0, 0.0);
    }
    pose.scale(entity_scale, entity_scale, entity_scale);
    pose.rotate_y_deg(180.0 - body_rot_deg);
    if anim.death_time > 0.0 {
        pose.rotate_z_deg(death_fall(anim.death_time) * FLIP_DEGREES);
    } else if anim.swim_amount > 0.0 {
        let target_x_rot = if anim.in_water {
            -90.0 - anim.x_rot_deg
        } else {
            -90.0
        };
        let x_angle = target_x_rot * anim.swim_amount;
        pose.rotate_x_deg(x_angle);
        if anim.visually_swimming {
            pose.translate(0.0, -1.0, 0.3);
        }
    }
    pose.scale(-1.0, -1.0, 1.0);
    pose.scale(AVATAR_SCALE, AVATAR_SCALE, AVATAR_SCALE);
    pose.translate(0.0, -1.501, 0.0);
    pose
}
