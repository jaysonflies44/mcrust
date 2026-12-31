//! Partial port of
//! `net/minecraft/client/player/AbstractClientPlayer`
//! — G11, TESTED_PARTIAL (tests/g11_bobbing.rs).
//!
//! Decompiled individually 2026-12-31
//! (research/decompiled/g11/, local only). Subset:
//! updateBob target and getFieldOfViewModifier, the two
//! animation-feel formulas Camera/GameRenderer consume.
//! Skin/profile/parrot/ears deferred (wide Steve runtime
//! skin, G7).
//!
//! Item-use scope (stated): the bow-draw FOV branch
//! (1 - square(min(ticksUsing/20,1))*0.15) and the
//! spyglass scoping return 0.1 are transcribed below but
//! unreachable in starter scope — no bow/spyglass item
//! exists and no starter item has a use duration. They
//! are parameters, never faked as active.

/// OG updateBob: onGround && !deadOrDying && !swimming
/// -> tBob = min(0.1F, horizontal delta-movement
/// distance), else 0. Sprinting therefore saturates the
/// same 0.1 cap as walking (bob amplitude does not grow
/// with sprint; phase advances faster via walkDist).
/// Airborne/falling/swimming decay bob toward 0 — OG
/// has no landing dip (verified: no landing term in
/// Camera/GameRenderer/ClientAvatarState, G11).
pub fn bob_target(
    on_ground: bool,
    dead_or_dying: bool,
    swimming: bool,
    horizontal_speed: f64,
) -> f32 {
    if on_ground && !dead_or_dying && !swimming {
        0.1f32.min(horizontal_speed as f32)
    } else {
        0.0
    }
}

/// OG getFieldOfViewModifier(firstPerson, effectScale).
/// `movement_speed_attribute` is the live MOVEMENT_SPEED
/// attribute value (player base 0.1, sprint modifier
/// +0.3 ADD_MULTIPLIED_TOTAL -> 0.13, so sprint
/// speedFactor 1.3 and modifier (1.3+1)/2 = 1.15);
/// `walking_speed` is abilities.getWalkingSpeed() (0.1).
/// Flying multiplies 1.1 first. Result is
/// lerp(effectScale, 1, modifier) with fovEffectScale.
#[allow(clippy::too_many_arguments)]
pub fn field_of_view_modifier(
    flying: bool,
    movement_speed_attribute: f64,
    walking_speed: f32,
    first_person: bool,
    effect_scale: f32,
    using_bow_ticks: Option<i32>,
    scoping: bool,
) -> f32 {
    let mut modifier = 1.0f32;
    if flying {
        modifier *= 1.1;
    }
    if walking_speed != 0.0 {
        let speed_factor = movement_speed_attribute as f32 / walking_speed;
        modifier *= (speed_factor + 1.0) / 2.0;
    }
    if let Some(ticks_using) = using_bow_ticks {
        let scale = (ticks_using as f32 / 20.0).min(1.0);
        modifier *= 1.0 - scale * scale * 0.15;
    } else if first_person && scoping {
        return 0.1;
    }
    // Mth.lerp(effectScale, 1.0F, modifier).
    1.0 + (modifier - 1.0) * effect_scale
}
