//! Port of `net/minecraft/world/inventory/ArmorSlot`
//! — G4, TESTED_PARTIAL. Decompiled individually
//! 2026-12-31 (tools/evidence_g4.py). G4 subset: the
//! empty-slot icons and mayPlace rule (equippable
//! only; no starter item qualifies, so placement is
//! refused honestly). Equip sound / onEquipItem
//! attribute application deferred with armor items.

pub const EMPTY_ARMOR_SLOT_HELMET: &str = "container/slot/helmet";
pub const EMPTY_ARMOR_SLOT_CHESTPLATE: &str = "container/slot/chestplate";
pub const EMPTY_ARMOR_SLOT_LEGGINGS: &str = "container/slot/leggings";
pub const EMPTY_ARMOR_SLOT_BOOTS: &str = "container/slot/boots";
/// InventoryMenu.EMPTY_ARMOR_SLOT_SHIELD (offhand).
pub const EMPTY_ARMOR_SLOT_SHIELD: &str = "container/slot/shield";
