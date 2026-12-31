//! Partial port of
//! `net/minecraft/client/renderer/GameRenderer` — G11,
//! TESTED_PARTIAL (tests/g11_bobbing.rs).
//!
//! Decompiled individually 2026-12-31
//! (research/decompiled/g11/, local only). Subset:
//! bobView + bobHurt exactly as OG composes them —
//! renderLevel builds a fresh PoseStack, applies
//! bobHurt first, then bobView when options.bobView,
//! and multiplies the projection matrix by the result
//! (projection * bob). renderItemInHand applies the
//! same bobHurt/bobView to the hand pose stack, so the
//! hand bobs/tilts with the world. Everything else
//! (post effects, portal/nausea spin, render targets)
//! deferred; portal/nausea have no starter source.
//!
//! Fall/landing: verified OG has NO landing dip term —
//! bob amplitude (ClientAvatarState.bob) decays to 0
//! while airborne and ramps back on ground contact;
//! that decay/ramp is the whole landing feel. Nothing
//! invented here.

use crate::platform::render_math::{Mat4, PoseStack};
use std::f32::consts::PI;

/// OG bobView: translate(sin(walk*PI)*bob*0.5,
/// -abs(cos(walk*PI)*bob), 0), rotate Z
/// sin(walk*PI)*bob*3 degrees, rotate X
/// abs(cos(walk*PI-0.2)*bob)*5 degrees. `walk` is
/// ClientAvatarState.getBackwardsInterpolatedWalkDistance
/// (negative, extrapolating), `bob` the interpolated
/// bob amount (0..0.1). Only for a player camera entity.
pub fn bob_view(pose: &mut PoseStack, backwards_walk_distance: f32, bob: f32) {
    let walk = backwards_walk_distance;
    pose.translate(
        (walk * PI).sin() * bob * 0.5,
        -((walk * PI).cos() * bob).abs(),
        0.0,
    );
    pose.rotate_z_deg((walk * PI).sin() * bob * 3.0);
    pose.rotate_x_deg(((walk * PI - 0.2).cos() * bob).abs() * 5.0);
}

/// OG bobHurt: death roll first (deadOrDying: rotate Z
/// 40 - 8000/(min(deathTime,20)+200) degrees), then the
/// hurt tilt: hurt = sin((hurtTime/hurtDuration)^4*PI),
/// rotate Y -hurtDir, rotate Z
/// -hurt*14*damageTiltStrength, rotate Y +hurtDir.
/// `hurt_time` is hurtTime - partialTicks and
/// `death_time` is deathTime + partialTicks (Camera
/// extractRenderState). Returns early after the death
/// roll when hurt_time < 0, exactly as OG.
#[allow(clippy::too_many_arguments)]
pub fn bob_hurt(
    pose: &mut PoseStack,
    dead_or_dying: bool,
    death_time: f32,
    hurt_time: f32,
    hurt_duration: i32,
    hurt_dir: f32,
    damage_tilt_strength: f64,
) {
    if dead_or_dying {
        let duration = death_time.min(20.0);
        pose.rotate_z_deg(40.0 - 8000.0 / (duration + 200.0));
    }
    if hurt_time < 0.0 {
        return;
    }
    let mut hurt = hurt_time / hurt_duration as f32;
    hurt = (hurt * hurt * hurt * hurt * PI).sin();
    pose.rotate_y_deg(-hurt_dir);
    let tilt_amount = -hurt * 14.0 * damage_tilt_strength as f32;
    pose.rotate_z_deg(tilt_amount);
    pose.rotate_y_deg(hurt_dir);
}

/// The combined OG bob stack for one frame: bobHurt,
/// then bobView iff options.bobView (wired live, G2
/// stored it). Applied as projection * bob for the
/// world and as the hand pose prefix for the hand.
#[allow(clippy::too_many_arguments)]
pub fn bob_matrix(
    bob_view_enabled: bool,
    backwards_walk_distance: f32,
    bob: f32,
    dead_or_dying: bool,
    death_time: f32,
    hurt_time: f32,
    hurt_duration: i32,
    hurt_dir: f32,
    damage_tilt_strength: f64,
) -> Mat4 {
    let mut pose = PoseStack::new();
    bob_hurt(
        &mut pose,
        dead_or_dying,
        death_time,
        hurt_time,
        hurt_duration,
        hurt_dir,
        damage_tilt_strength,
    );
    if bob_view_enabled {
        bob_view(&mut pose, backwards_walk_distance, bob);
    }
    pose.last()
}
