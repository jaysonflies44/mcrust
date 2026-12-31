//! Port of `net/minecraft/world/inventory/ResultSlot`
//! — G4, TESTED_PARTIAL. Decompiled individually
//! 2026-12-31 (tools/evidence_g4.py). G4 subset:
//! mayPlace is always false; the result stays empty
//! because recipes are deferred (result empty honest,
//! never a fake craft). onTake recipe bookkeeping /
//! unlocks deferred with the recipe system.

/// OG ResultSlot.mayPlace.
pub fn may_place() -> bool {
    false
}
