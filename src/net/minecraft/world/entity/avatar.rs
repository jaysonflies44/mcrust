//! Partial port of `net/minecraft/world/entity/Avatar`
//! — G11, TESTED_PARTIAL (tests/g11_bobbing.rs).
//!
//! Decompiled individually 2026-12-31
//! (research/decompiled/g11/, local only). Subset: the
//! POSES dimension map values the starter player can
//! reach (standing / crouching / swimming / fall-flying /
//! spin-attack / dying) and getDefaultDimensions'
//! standing fallback. Sleeping dimensions come from
//! LivingEntity.SLEEPING_DIMENSIONS (beds deferred, no
//! sleeping in starter scope — recorded, not invented).
//! Synched data / profile / model-part mask deferred
//! (options model_parts already covers visibility).

use super::pose::Pose;

pub const DEFAULT_EYE_HEIGHT: f32 = 1.62;
/// Avatar.CROUCH_BB_HEIGHT (private in OG).
pub const CROUCH_BB_HEIGHT: f32 = 1.5;
pub const SWIMMING_BB_WIDTH: f32 = 0.6;
pub const SWIMMING_BB_HEIGHT: f32 = 0.6;

/// EntityDimensions subset: width / height / eyeHeight.
/// OG scalable vs fixed distinction only matters under a
/// scale attribute (starter scale 1); `fixed` records it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntityDimensions {
    pub width: f32,
    pub height: f32,
    pub eye_height: f32,
    pub fixed: bool,
}

pub const STANDING_DIMENSIONS: EntityDimensions = EntityDimensions {
    width: 0.6,
    height: 1.8,
    eye_height: 1.62,
    fixed: false,
};
pub const CROUCHING_DIMENSIONS: EntityDimensions = EntityDimensions {
    width: 0.6,
    height: CROUCH_BB_HEIGHT,
    eye_height: 1.27,
    fixed: false,
};
pub const SWIMMING_DIMENSIONS: EntityDimensions = EntityDimensions {
    width: SWIMMING_BB_WIDTH,
    height: SWIMMING_BB_HEIGHT,
    eye_height: 0.4,
    fixed: false,
};
/// FALL_FLYING and SPIN_ATTACK share the swimming box.
pub const FALL_FLYING_DIMENSIONS: EntityDimensions = SWIMMING_DIMENSIONS;
pub const SPIN_ATTACK_DIMENSIONS: EntityDimensions = SWIMMING_DIMENSIONS;
pub const DYING_DIMENSIONS: EntityDimensions = EntityDimensions {
    width: 0.2,
    height: 0.2,
    eye_height: 1.62,
    fixed: true,
};

/// LivingEntity.SLEEPING_DIMENSIONS (fixed 0.2x0.2,
/// eye 0.2); beds/sleep deferred, value exact.
pub const SLEEPING_DIMENSIONS: EntityDimensions = EntityDimensions {
    width: 0.2,
    height: 0.2,
    eye_height: 0.2,
    fixed: true,
};

/// OG Avatar.getDefaultDimensions: POSES.getOrDefault
/// (pose, STANDING_DIMENSIONS).
pub fn get_default_dimensions(pose: Pose) -> EntityDimensions {
    match pose {
        Pose::Sleeping => SLEEPING_DIMENSIONS,
        Pose::Crouching => CROUCHING_DIMENSIONS,
        Pose::Swimming => SWIMMING_DIMENSIONS,
        Pose::FallFlying => FALL_FLYING_DIMENSIONS,
        Pose::SpinAttack => SPIN_ATTACK_DIMENSIONS,
        Pose::Dying => DYING_DIMENSIONS,
        _ => STANDING_DIMENSIONS,
    }
}
