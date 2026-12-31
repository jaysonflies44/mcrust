//! Port of `net/minecraft/world/inventory/TransientCraftingContainer` — G4, TESTED_PARTIAL.
//! Decompiled individually 2026-12-31
//! (tools/evidence_g4.py). The inventory menu's 2x2
//! grid container; menu slotsChanged notification is
//! folded into the menu (recipes deferred, so no
//! result recompute exists to notify).

use super::crafting_container::CraftingContainer;

pub fn new_inventory_grid() -> CraftingContainer {
    CraftingContainer::new(2, 2)
}
