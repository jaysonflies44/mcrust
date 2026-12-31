//! Stream H whole-game OG audit: targeted tests for the
//! small unowned-area fixes (inventory rules). OG refs:
//! decompiled 26.4.1 Inventory (isEmpty checks items AND
//! equipment; SLOT_BODY_ARMOR 41, SLOT_SADDLE 42,
//! POP_TIME_DURATION 5, SLOT_OFFHAND 40).

use mcrust::net::minecraft::world::entity::player::inventory::{
    Inventory, POP_TIME_DURATION, SLOT_BODY_ARMOR, SLOT_OFFHAND, SLOT_SADDLE,
};
use mcrust::net::minecraft::world::item::item_stack::ItemStack;

#[test]
fn inventory_is_empty_checks_equipment() {
    let mut inv = Inventory::new();
    assert!(inv.is_empty());
    // Equipment-only stack (offhand 40) => not empty (OG).
    inv.set_item(SLOT_OFFHAND, ItemStack::new(1, 1));
    assert!(!inv.is_empty());
    inv.set_item(SLOT_OFFHAND, ItemStack::EMPTY);
    assert!(inv.is_empty());
    // Armor slot 36 and saddle slot 42 likewise.
    inv.set_item(36, ItemStack::new(1, 1));
    assert!(!inv.is_empty());
    inv.set_item(36, ItemStack::EMPTY);
    inv.set_item(SLOT_SADDLE, ItemStack::new(1, 1));
    assert!(!inv.is_empty());
}

#[test]
fn inventory_og_slot_constants() {
    assert_eq!(SLOT_OFFHAND, 40);
    assert_eq!(SLOT_BODY_ARMOR, 41);
    assert_eq!(SLOT_SADDLE, 42);
    assert_eq!(POP_TIME_DURATION, 5);
}
