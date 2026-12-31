//! Port of `net/minecraft/world/level/block/FallingBlock` —
//! C7, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-30 (evidence_c7.py): onPlace and
//! neighbour updateShape schedule a tick with delay 2; the tick
//! spawns FallingBlockEntity when the block below is free and
//! y >= minY. isFree = air / fire tag / liquid / replaceable;
//! starter scope reduces to air-or-replaceable. Scheduling and
//! entity spawn live in MultiPlayerGameMode (adaptation:
//! LevelTicks/Level entity list not yet ported).

use super::state::block_state::BlockState;

/// OG scheduleTick delay in onPlace/updateShape.
pub const FALL_SCHEDULE_DELAY: i32 = 2;

pub fn is_free(state: &BlockState, replaceable: bool) -> bool {
    state.is_air() || replaceable
}
