//! Port of `net/minecraft/world/inventory/ContainerInput`
//! — G4, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-31 (tools/evidence_g4.py):
//! the seven OG container click inputs, in OG order.
//! QUICK_CRAFT (drag-distribute) and CLONE (creative
//! middle-click) are named here; their handlers are
//! deferred (KNOWN_DIFFERENCES G4), never faked.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainerInput {
    Pickup,
    QuickMove,
    Swap,
    Clone,
    Throw,
    QuickCraft,
    PickupAll,
}
