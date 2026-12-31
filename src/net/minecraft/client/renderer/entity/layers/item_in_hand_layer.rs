//! Partial port of
//! `net/minecraft/client/renderer/entity/layers/ItemInHandLayer`
//! — G7, TESTED_PARTIAL (tests/g7_model_hand.rs).
//!
//! Decompiled individually 2026-12-31: translateToHand,
//! rotate X -90, rotate Y 180, translate adult offset
//! ((left?-1:1)/16, 2/16, -10/16); the item display
//! transform (thirdperson_*hand) applies after this pose.
//! Spear/use-item special cases deferred.

use crate::net::minecraft::client::model::player::player_model::PlayerModel;
use crate::platform::render_math::PoseStack;

/// Pose inside the entity pose for one hand's item.
pub fn item_in_hand_pose(
    model: &mut PlayerModel,
    entity_pose: &PoseStack,
    left_arm: bool,
) -> PoseStack {
    let mut pose = entity_pose.clone();
    model.translate_to_hand(left_arm, &mut pose);
    pose.rotate_x_deg(-90.0);
    pose.rotate_y_deg(180.0);
    pose.translate(
        (if left_arm { -1.0 } else { 1.0 }) / 16.0,
        2.0 / 16.0,
        -10.0 / 16.0,
    );
    pose
}
