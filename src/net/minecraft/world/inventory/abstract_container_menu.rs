//! Port of `net/minecraft/world/inventory/AbstractContainerMenu` — G4, TESTED_PARTIAL.
//! Decompiled individually + bytecode-checked
//! 2026-12-31 (tools/evidence_g4.py).
//!
//! G4 subset: slot pitch constants, the standard
//! inventory/hotbar slot construction order
//! (extended 27 first, then hotbar at top+58), the
//! crafting-grid construction, moveItemStackTo
//! (merge-then-fill, forward/reverse), and the
//! doClick PICKUP / QUICK_MOVE / SWAP / THROW /
//! PICKUP_ALL semantics implemented by
//! InventoryMenu::clicked. QUICK_CRAFT drag-distribute
//! and CLONE are deferred (KNOWN_DIFFERENCES G4);
//! container listeners / remote sync / stateId are
//! Phase 12 (in-process adaptation, DECISIONS C8).

use super::slot::Section;
use crate::net::minecraft::world::item::item_stack::ItemStack;

pub const SLOT_SIZE: i32 = 18;
pub const SLOTS_PER_ROW: i32 = 9;
pub const CARRIED_SLOT_SIZE: i32 = i32::MAX;
/// OG clicked() outside-slot index (drop carried).
pub const OUTSIDE_SLOT: i32 = -999;

/// One constructed slot position:
/// (container_slot, x, y, section).
pub type SlotPos = (usize, i32, i32, Section);

/// OG addInventoryExtendedSlots: rows y=0..3,
/// container slot x+(y+1)*9 at left+x*18, top+y*18.
pub fn add_inventory_extended_slots(left: i32, top: i32) -> Vec<SlotPos> {
    let mut out = Vec::new();
    for y in 0..3 {
        for x in 0..9 {
            out.push((
                (x + (y + 1) * 9) as usize,
                left + x * 18,
                top + y * 18,
                Section::Inventory,
            ));
        }
    }
    out
}

/// OG addInventoryHotbarSlots: container slot x at
/// left+x*18, top.
pub fn add_inventory_hotbar_slots(left: i32, top: i32) -> Vec<SlotPos> {
    (0..9)
        .map(|x| (x as usize, left + x * 18, top, Section::Hotbar))
        .collect()
}

/// OG addStandardInventorySlots: extended, then
/// hotbar at top+58 (54 + 4 separator).
pub fn add_standard_inventory_slots(left: i32, top: i32) -> Vec<SlotPos> {
    let mut out = add_inventory_extended_slots(left, top);
    out.extend(add_inventory_hotbar_slots(left, top + 58));
    out
}

/// OG AbstractCraftingMenu.addCraftingGridSlots:
/// row-major, container slot x+y*width at
/// left+x*18, top+y*18, Section.INPUT.
pub fn add_crafting_grid_slots(width: usize, height: usize, left: i32, top: i32) -> Vec<SlotPos> {
    let mut out = Vec::new();
    for y in 0..height {
        for x in 0..width {
            out.push((
                x + y * width,
                left + x as i32 * 18,
                top + y as i32 * 18,
                Section::Input,
            ));
        }
    }
    out
}

/// OG moveItemStackTo(stack, start, end, reverse):
/// first merge into same-item stacks with space
/// (respecting each slot's max), then fill empty
/// slots that mayPlace. Returns true when anything
/// moved. `get`/`set`/`may_place`/`max_size` address
/// menu slot indices in [start, end).
#[allow(clippy::too_many_arguments)]
pub fn move_item_stack_to(
    stack: &mut ItemStack,
    start: usize,
    end: usize,
    reverse: bool,
    get: &dyn Fn(usize) -> ItemStack,
    set: &mut dyn FnMut(usize, ItemStack),
    may_place: &dyn Fn(usize, &ItemStack) -> bool,
    max_size: &dyn Fn(usize, &ItemStack) -> i32,
) -> bool {
    if stack.is_empty() || start >= end {
        return false;
    }
    let order: Vec<usize> = if reverse {
        (start..end).rev().collect()
    } else {
        (start..end).collect()
    };
    let mut moved = false;
    for &i in &order {
        if stack.is_empty() {
            break;
        }
        let mut target = get(i);
        if !target.is_empty()
            && ItemStack::is_same_item_same_components(&target, stack)
            && may_place(i, stack)
        {
            let cap = max_size(i, &target);
            let space = cap - target.get_count();
            if space > 0 {
                let amount = space.min(stack.get_count());
                target.grow(amount);
                set(i, target);
                stack.shrink(amount);
                moved = true;
            }
        }
    }
    for &i in &order {
        if stack.is_empty() {
            break;
        }
        if get(i).is_empty() && may_place(i, stack) {
            let cap = max_size(i, stack);
            let amount = cap.min(stack.get_count());
            set(i, stack.copy_with_count(amount));
            stack.shrink(amount);
            moved = true;
        }
    }
    moved
}
