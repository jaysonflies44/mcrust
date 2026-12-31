//! Port of `net/minecraft/world/inventory/Slot` — G4,
//! TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-31 (tools/evidence_g4.py).
//! G4 subset: slot geometry (x/y in container image
//! coordinates, 16x16 item area inside the 18px pitch),
//! container index, Section, mayPlace/mayPickup/
//! getMaxStackSize rules for the survival inventory
//! menu. Storage lives in the owning containers
//! (Inventory / crafting / result), as in OG; this
//! struct is the OG Slot descriptor. Narration,
//! background-icon rendering state and SlotAccess are
//! deferred.

use crate::net::minecraft::world::item::item_stack::ItemStack;

/// OG Slot.Section (narration grouping).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Equipment,
    Container,
    Input,
    SecondInput,
    Fuel,
    Result,
    Inventory,
    Hotbar,
    DestroyItem,
}

/// Which OG Slot subclass behaviour applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotKind {
    /// Plain Slot: mayPlace always true.
    Normal,
    /// ArmorSlot: mayPlace only for an equippable item
    /// matching the equipment slot. No starter item is
    /// equippable (no armor in starter scope), so every
    /// starter stack is refused; pickup still allowed.
    Armor,
    /// ResultSlot: mayPlace always false.
    Result,
    /// InventoryMenu offhand slot (anonymous Slot
    /// subclass): mayPlace always true, shield empty
    /// icon.
    Offhand,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    /// Menu slot index (OG Slot.index, set by addSlot).
    pub index: usize,
    /// Index inside the backing container.
    pub container_slot: usize,
    pub x: i32,
    pub y: i32,
    pub section: Section,
    pub kind: SlotKind,
    /// OG getNoItemIcon sprite id, when the slot has one
    /// (armor pieces / shield).
    pub no_item_icon: Option<&'static str>,
}

impl Slot {
    pub fn new(
        index: usize,
        container_slot: usize,
        x: i32,
        y: i32,
        section: Section,
        kind: SlotKind,
        no_item_icon: Option<&'static str>,
    ) -> Self {
        Self {
            index,
            container_slot,
            x,
            y,
            section,
            kind,
            no_item_icon,
        }
    }

    /// OG Slot.mayPlace / ArmorSlot.mayPlace /
    /// ResultSlot.mayPlace subset. Armor equippable
    /// check: no starter-scope item carries an
    /// equippable component, so armor slots refuse all
    /// current stacks honestly instead of accepting
    /// blocks as helmets.
    pub fn may_place(&self, _stack: &ItemStack) -> bool {
        match self.kind {
            SlotKind::Normal | SlotKind::Offhand => true,
            SlotKind::Armor | SlotKind::Result => false,
        }
    }

    /// OG Slot.mayPickup: true for every survival
    /// inventory slot (ResultSlot overrides only
    /// mayPlace + onTake bookkeeping).
    pub fn may_pickup(&self) -> bool {
        true
    }

    /// OG Slot.getMaxStackSize(stack): container max
    /// (99) capped by the item max (64 starter).
    pub fn get_max_stack_size(&self, stack: &ItemStack) -> i32 {
        99.min(stack.get_max_stack_size())
    }

    /// Item draw position: slot x/y is the 16x16 item
    /// origin in OG (Slot.x/Slot.y), pitch 18.
    pub fn is_mouse_over(&self, left_pos: i32, top_pos: i32, mouse_x: f64, mouse_y: f64) -> bool {
        let x = (left_pos + self.x) as f64;
        let y = (top_pos + self.y) as f64;
        mouse_x >= x - 1.0 && mouse_x < x + 17.0 && mouse_y >= y - 1.0 && mouse_y < y + 17.0
    }
}
