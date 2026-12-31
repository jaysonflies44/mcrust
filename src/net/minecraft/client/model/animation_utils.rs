//! Partial port of `net/minecraft/client/model/AnimationUtils`
//! — G7, TESTED_PARTIAL. bobModelPart/bobArms transcribed
//! (decompiled 2026-12-31); crossbow/zombie/spear helpers
//! deferred.

use super::geom::model_part::ModelPart;

pub fn bob_model_part(model_part: &mut ModelPart, age_in_ticks: f32, scale: f32) {
    model_part.z_rot += scale * ((age_in_ticks * 0.09).cos() * 0.05 + 0.05);
    model_part.x_rot += scale * ((age_in_ticks * 0.067).sin() * 0.05);
}

pub fn bob_arms(right_arm: &mut ModelPart, left_arm: &mut ModelPart, age_in_ticks: f32) {
    bob_model_part(right_arm, age_in_ticks, 1.0);
    bob_model_part(left_arm, age_in_ticks, -1.0);
}
