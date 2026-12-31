//! Port of `net/minecraft/server/level/ServerPlayer` — G3
//! subset, TESTED_PARTIAL (tools/evidence_g3.py). The
//! in-process adaptation (DECISIONS.md C8) runs these
//! server rules on the local player: jump/sprint movement
//! exhaustion, peaceful tickRegeneration timing, FoodData
//! tick in doTick, respawn restoreFrom semantics. The
//! class itself (connection, advancements, stats, game
//! mode object) is deferred with Phase 12; only the pure
//! rule helpers LocalPlayer consumes live here.

/// ServerPlayer.jumpFromGround exhaustion.
pub fn jump_exhaustion(sprinting: bool) -> f32 {
    if sprinting {
        0.2
    } else {
        0.05
    }
}

/// ServerPlayer.checkMovementStatistics on-ground sprint
/// branch: horizontalDistance = round(sqrt(dx^2+dz^2)*100)
/// cm; exhaustion 0.1 * cm * 0.01. Walk/crouch charge
/// 0.0 (FoodConstants EXHAUSTION_WALK/CROUCH); swim/
/// underwater/climb/fly branches deferred (G5/G9).
pub fn sprint_movement_exhaustion(dx: f64, dz: f64) -> f32 {
    if dx == 0.0 && dz == 0.0 {
        return 0.0;
    }
    let horizontal_distance_cm = ((dx * dx + dz * dz).sqrt() as f32 * 100.0).round() as i32;
    if horizontal_distance_cm > 0 {
        0.1 * horizontal_distance_cm as f32 * 0.01
    } else {
        0.0
    }
}

/// ServerPlayer.tickRegeneration (Peaceful) periods.
pub const PEACEFUL_HEAL_PERIOD_TICKS: i32 = 20;
pub const PEACEFUL_FOOD_PERIOD_TICKS: i32 = 10;
