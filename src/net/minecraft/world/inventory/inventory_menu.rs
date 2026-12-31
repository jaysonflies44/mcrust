//! Port of `net/minecraft/world/inventory/InventoryMenu` — G4, TESTED_PARTIAL. Decompiled
//! individually + bytecode-checked 2026-12-31
//! (tools/evidence_g4.py).
//!
//! OG construction order (46 menu slots):
//! 0 result (154,28), 1..5 crafting 2x2 at (98,18),
//! 5..9 armor head/chest/legs/feet at (8, 8+i*18)
//! backed by inventory 39/38/37/36, 9..36 extended
//! inventory at (8,84), 36..45 hotbar at (8,142),
//! 45 offhand (77,62) backed by inventory 40.
//!
//! Click semantics are OG AbstractContainerMenu
//! .doClick for PICKUP (primary all / secondary
//! half-ceil pickup, place-one), QUICK_MOVE
//! (InventoryMenu.quickMoveStack ranges), SWAP
//! (number-key / offhand), THROW (drop one / all)
//! and PICKUP_ALL (double-click gather, result slot
//! excluded). Outside click (-999) drops carried
//! (all / one). QUICK_CRAFT drag-distribute and
//! CLONE deferred. Recipes deferred: result slot is
//! real but always empty; crafting items movable;
//! removed() returns crafting + carried stacks to
//! the caller for place-back-or-drop (OG
//! clearContainer + dropOrPlaceInInventory).
//! Equipment-slot quick-move targets: no starter
//! item is armor/offhand-equippable, so those OG
//! branches never trigger for starter stacks
//! (documented, not faked).

use super::abstract_container_menu::{
    add_crafting_grid_slots, add_standard_inventory_slots, move_item_stack_to, OUTSIDE_SLOT,
};
use super::armor_slot::{
    EMPTY_ARMOR_SLOT_BOOTS, EMPTY_ARMOR_SLOT_CHESTPLATE, EMPTY_ARMOR_SLOT_HELMET,
    EMPTY_ARMOR_SLOT_LEGGINGS, EMPTY_ARMOR_SLOT_SHIELD,
};
use super::container_input::ContainerInput;
use super::crafting_container::CraftingContainer;
use super::result_container::ResultContainer;
use super::slot::{Section, Slot, SlotKind};
use super::transient_crafting_container;
use crate::net::minecraft::world::entity::player::inventory::Inventory;
use crate::net::minecraft::world::item::item_stack::ItemStack;

pub const RESULT_SLOT: usize = 0;
pub const CRAFTING_GRID_WIDTH: usize = 2;
pub const CRAFTING_GRID_HEIGHT: usize = 2;
pub const ARMOR_SLOT_START: usize = 5;
pub const ARMOR_SLOT_COUNT: usize = 4;
pub const ARMOR_SLOT_END: usize = 9;
pub const SLOT_COUNT: usize = 46;
pub const OFFHAND_MENU_SLOT: usize = 45;

/// Outcome of a click that drops items into the world
/// (OG player.drop). Caller spawns ItemEntities.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClickOutcome {
    pub dropped: Vec<ItemStack>,
}

#[derive(Clone, Debug)]
pub struct InventoryMenu {
    pub slots: Vec<Slot>,
    pub craft_slots: CraftingContainer,
    pub result_slots: ResultContainer,
    carried: ItemStack,
    pub active: bool,
}

impl Default for InventoryMenu {
    fn default() -> Self {
        Self::new()
    }
}

impl InventoryMenu {
    pub fn new() -> Self {
        let mut slots: Vec<Slot> = Vec::with_capacity(SLOT_COUNT);
        // addResultSlot(owner, 154, 28)
        slots.push(Slot::new(
            0,
            0,
            154,
            28,
            Section::Result,
            SlotKind::Result,
            None,
        ));
        // addCraftingGridSlots(98, 18)
        for (container_slot, x, y, section) in
            add_crafting_grid_slots(CRAFTING_GRID_WIDTH, CRAFTING_GRID_HEIGHT, 98, 18)
        {
            let index = slots.len();
            slots.push(Slot::new(
                index,
                container_slot,
                x,
                y,
                section,
                SlotKind::Normal,
                None,
            ));
        }
        // Armor HEAD/CHEST/LEGS/FEET, inventory 39-i.
        let icons = [
            EMPTY_ARMOR_SLOT_HELMET,
            EMPTY_ARMOR_SLOT_CHESTPLATE,
            EMPTY_ARMOR_SLOT_LEGGINGS,
            EMPTY_ARMOR_SLOT_BOOTS,
        ];
        for (i, icon) in icons.iter().enumerate() {
            let index = slots.len();
            slots.push(Slot::new(
                index,
                39 - i,
                8,
                8 + i as i32 * 18,
                Section::Equipment,
                SlotKind::Armor,
                Some(icon),
            ));
        }
        // addStandardInventorySlots(inventory, 8, 84)
        for (container_slot, x, y, section) in add_standard_inventory_slots(8, 84) {
            let index = slots.len();
            slots.push(Slot::new(
                index,
                container_slot,
                x,
                y,
                section,
                SlotKind::Normal,
                None,
            ));
        }
        // Offhand: inventory 40 at (77, 62).
        let index = slots.len();
        slots.push(Slot::new(
            index,
            40,
            77,
            62,
            Section::Equipment,
            SlotKind::Offhand,
            Some(EMPTY_ARMOR_SLOT_SHIELD),
        ));
        debug_assert_eq!(slots.len(), SLOT_COUNT);
        Self {
            slots,
            craft_slots: transient_crafting_container::new_inventory_grid(),
            result_slots: ResultContainer::new(),
            carried: ItemStack::EMPTY,
            active: true,
        }
    }

    pub fn get_carried(&self) -> ItemStack {
        self.carried
    }
    pub fn set_carried(&mut self, stack: ItemStack) {
        self.carried = stack;
    }

    pub fn get_slot_item(&self, inventory: &Inventory, menu_slot: usize) -> ItemStack {
        let Some(slot) = self.slots.get(menu_slot) else {
            return ItemStack::EMPTY;
        };
        match slot.kind {
            SlotKind::Result => self.result_slots.get_item(),
            _ if (1..5).contains(&menu_slot) => self.craft_slots.get_item(slot.container_slot),
            _ => inventory.get_item(slot.container_slot),
        }
    }

    pub fn set_slot_item(&mut self, inventory: &mut Inventory, menu_slot: usize, stack: ItemStack) {
        let Some(slot) = self.slots.get(menu_slot).copied() else {
            return;
        };
        let stack = if stack.is_empty() {
            ItemStack::EMPTY
        } else {
            stack
        };
        match slot.kind {
            SlotKind::Result => self.result_slots.set_item(stack),
            _ if (1..5).contains(&menu_slot) => {
                self.craft_slots.set_item(slot.container_slot, stack)
            }
            _ => inventory.set_item(slot.container_slot, stack),
        }
    }

    /// OG InventoryMenu.isHotbarSlot.
    pub fn is_hotbar_slot(slot: usize) -> bool {
        (36..45).contains(&slot) || slot == 45
    }

    /// OG stillValid: always true for inventory menu.
    pub fn still_valid(&self) -> bool {
        true
    }

    fn move_to(
        &mut self,
        inventory: &mut Inventory,
        stack: &mut ItemStack,
        start: usize,
        end: usize,
        reverse: bool,
    ) -> bool {
        // Snapshot-based closures: collect current items,
        // run the OG algorithm, write back. Slot count
        // is 46, so this is trivially cheap and avoids
        // borrow splitting across menu + inventory.
        let items = std::cell::RefCell::new(
            (0..SLOT_COUNT)
                .map(|i| self.get_slot_item(inventory, i))
                .collect::<Vec<ItemStack>>(),
        );
        let slots = self.slots.clone();
        let moved = move_item_stack_to(
            stack,
            start,
            end,
            reverse,
            &|i| items.borrow()[i],
            &mut |i, s| items.borrow_mut()[i] = s,
            &|i, s| slots[i].may_place(s),
            &|i, s| slots[i].get_max_stack_size(s),
        );
        if moved {
            let items = items.into_inner();
            for (i, stack) in items.iter().enumerate().take(end).skip(start) {
                self.set_slot_item(inventory, i, *stack);
            }
        }
        moved
    }

    /// OG InventoryMenu.quickMoveStack ranges:
    /// result -> 9..45 reverse; crafting/armor ->
    /// 9..45; extended 9..36 -> hotbar 36..45;
    /// hotbar 36..45 -> extended 9..36; offhand ->
    /// 9..45. (Armor/offhand equip branches need an
    /// equippable item; none in starter scope.)
    pub fn quick_move_stack(&mut self, inventory: &mut Inventory, slot_index: usize) -> ItemStack {
        if slot_index >= SLOT_COUNT {
            return ItemStack::EMPTY;
        }
        let mut stack = self.get_slot_item(inventory, slot_index);
        if stack.is_empty() {
            return ItemStack::EMPTY;
        }
        let clicked = stack.copy();
        let moved = if slot_index == 0 {
            self.move_to(inventory, &mut stack, 9, 45, true)
        } else if (1..9).contains(&slot_index) {
            self.move_to(inventory, &mut stack, 9, 45, false)
        } else if (9..36).contains(&slot_index) {
            self.move_to(inventory, &mut stack, 36, 45, false)
        } else if (36..45).contains(&slot_index) {
            self.move_to(inventory, &mut stack, 9, 36, false)
        } else {
            self.move_to(inventory, &mut stack, 9, 45, false)
        };
        if !moved {
            return ItemStack::EMPTY;
        }
        if stack.is_empty() {
            self.set_slot_item(inventory, slot_index, ItemStack::EMPTY);
        } else {
            self.set_slot_item(inventory, slot_index, stack);
        }
        if stack.get_count() == clicked.get_count() {
            return ItemStack::EMPTY;
        }
        clicked
    }

    /// OG AbstractContainerMenu.clicked / doClick
    /// subset. button: 0 primary, 1 secondary
    /// (SWAP: hotbar index 0..9 or 40 offhand;
    /// THROW: 0 one, 1 all).
    pub fn clicked(
        &mut self,
        inventory: &mut Inventory,
        slot_index: i32,
        button: i32,
        input: ContainerInput,
    ) -> ClickOutcome {
        let mut outcome = ClickOutcome::default();
        match input {
            ContainerInput::Pickup | ContainerInput::QuickMove => {
                if !(0..=1).contains(&button) {
                    return outcome;
                }
                if slot_index == OUTSIDE_SLOT {
                    if !self.carried.is_empty() {
                        if button == 0 {
                            outcome.dropped.push(self.carried);
                            self.carried = ItemStack::EMPTY;
                        } else {
                            let one = self.carried.split(1);
                            if self.carried.is_empty() {
                                self.carried = ItemStack::EMPTY;
                            }
                            outcome.dropped.push(one);
                        }
                    }
                    return outcome;
                }
                if slot_index < 0 || slot_index as usize >= SLOT_COUNT {
                    return outcome;
                }
                let slot_index = slot_index as usize;
                if input == ContainerInput::QuickMove {
                    // OG: repeat while same item remains
                    // (result-slot crafting loop).
                    let mut clicked = self.quick_move_stack(inventory, slot_index);
                    while !clicked.is_empty()
                        && ItemStack::is_same_item_same_components(
                            &self.get_slot_item(inventory, slot_index),
                            &clicked,
                        )
                    {
                        clicked = self.quick_move_stack(inventory, slot_index);
                    }
                    return outcome;
                }
                // PICKUP
                let slot = self.slots[slot_index];
                let clicked = self.get_slot_item(inventory, slot_index);
                let carried = self.carried;
                if clicked.is_empty() {
                    if !carried.is_empty() && slot.may_place(&carried) {
                        let amount = if button == 0 { carried.get_count() } else { 1 };
                        let placed = amount.min(slot.get_max_stack_size(&carried));
                        self.set_slot_item(inventory, slot_index, carried.copy_with_count(placed));
                        let mut left = carried;
                        left.shrink(placed);
                        self.carried = if left.is_empty() {
                            ItemStack::EMPTY
                        } else {
                            left
                        };
                    }
                } else if slot.may_pickup() {
                    if carried.is_empty() {
                        let amount = if button == 0 {
                            clicked.get_count()
                        } else {
                            (clicked.get_count() + 1) / 2
                        };
                        let mut remaining = clicked;
                        let taken = remaining.split(amount);
                        self.set_slot_item(
                            inventory,
                            slot_index,
                            if remaining.is_empty() {
                                ItemStack::EMPTY
                            } else {
                                remaining
                            },
                        );
                        self.carried = taken;
                    } else if slot.may_place(&carried) {
                        if ItemStack::is_same_item_same_components(&clicked, &carried) {
                            let amount = if button == 0 { carried.get_count() } else { 1 };
                            let space = slot.get_max_stack_size(&clicked) - clicked.get_count();
                            let placed = amount.min(space.max(0));
                            if placed > 0 {
                                let mut merged = clicked;
                                merged.grow(placed);
                                self.set_slot_item(inventory, slot_index, merged);
                                let mut left = carried;
                                left.shrink(placed);
                                self.carried = if left.is_empty() {
                                    ItemStack::EMPTY
                                } else {
                                    left
                                };
                            }
                        } else if carried.get_count() <= slot.get_max_stack_size(&carried) {
                            // Swap carried <-> slot.
                            self.set_slot_item(inventory, slot_index, carried);
                            self.carried = clicked;
                        }
                    } else if ItemStack::is_same_item_same_components(&clicked, &carried) {
                        // OG: gather from a mayPlace=false
                        // slot into carried up to max.
                        let space = carried.get_max_stack_size() - carried.get_count();
                        if space > 0 {
                            let mut remaining = clicked;
                            let taken = remaining.split(space.min(clicked.get_count()));
                            let mut new_carried = carried;
                            new_carried.grow(taken.get_count());
                            self.carried = new_carried;
                            self.set_slot_item(
                                inventory,
                                slot_index,
                                if remaining.is_empty() {
                                    ItemStack::EMPTY
                                } else {
                                    remaining
                                },
                            );
                        }
                    }
                }
            }
            ContainerInput::Swap => {
                if slot_index < 0 || slot_index as usize >= SLOT_COUNT {
                    return outcome;
                }
                if !((0..9).contains(&button) || button == 40) {
                    return outcome;
                }
                let slot_index = slot_index as usize;
                let slot = self.slots[slot_index];
                let source = inventory.get_item(button as usize);
                let target = self.get_slot_item(inventory, slot_index);
                if source.is_empty() && target.is_empty() {
                    return outcome;
                }
                if source.is_empty() {
                    if slot.may_pickup() {
                        inventory.set_item(button as usize, target);
                        self.set_slot_item(inventory, slot_index, ItemStack::EMPTY);
                    }
                } else if target.is_empty() {
                    if slot.may_place(&source) {
                        let max = slot.get_max_stack_size(&source);
                        if source.get_count() > max {
                            let mut rest = source;
                            let placed = rest.split(max);
                            self.set_slot_item(inventory, slot_index, placed);
                            inventory.set_item(button as usize, rest);
                        } else {
                            inventory.set_item(button as usize, ItemStack::EMPTY);
                            self.set_slot_item(inventory, slot_index, source);
                        }
                    }
                } else if slot.may_pickup() && slot.may_place(&source) {
                    let max = slot.get_max_stack_size(&source);
                    if source.get_count() > max {
                        let mut rest = source;
                        let placed = rest.split(max);
                        self.set_slot_item(inventory, slot_index, placed);
                        inventory.set_item(button as usize, rest);
                        // OG: inventory.add(target) or drop.
                        let mut leftover = target;
                        if !inventory.add(&mut leftover) && !leftover.is_empty() {
                            outcome.dropped.push(leftover);
                        }
                    } else {
                        inventory.set_item(button as usize, target);
                        self.set_slot_item(inventory, slot_index, source);
                    }
                }
            }
            ContainerInput::Throw => {
                if !self.carried.is_empty() || slot_index < 0 || slot_index as usize >= SLOT_COUNT {
                    return outcome;
                }
                let slot_index = slot_index as usize;
                let stack = self.get_slot_item(inventory, slot_index);
                if stack.is_empty() || !self.slots[slot_index].may_pickup() {
                    return outcome;
                }
                let amount = if button == 0 { 1 } else { stack.get_count() };
                let mut remaining = stack;
                let taken = remaining.split(amount);
                self.set_slot_item(
                    inventory,
                    slot_index,
                    if remaining.is_empty() {
                        ItemStack::EMPTY
                    } else {
                        remaining
                    },
                );
                outcome.dropped.push(taken);
            }
            ContainerInput::PickupAll => {
                if slot_index < 0 || slot_index as usize >= SLOT_COUNT {
                    return outcome;
                }
                let slot_index = slot_index as usize;
                let mut carried = self.carried;
                if carried.is_empty() {
                    return outcome;
                }
                let clicked = self.get_slot_item(inventory, slot_index);
                if !clicked.is_empty() && self.slots[slot_index].may_pickup() {
                    return outcome;
                }
                // OG two passes: partial stacks first,
                // then full; result slot excluded
                // (canTakeItemForPickAll).
                for pass in 0..2 {
                    for i in 0..SLOT_COUNT {
                        if carried.get_count() >= carried.get_max_stack_size() {
                            break;
                        }
                        if i == RESULT_SLOT {
                            continue;
                        }
                        let target = self.get_slot_item(inventory, i);
                        if target.is_empty()
                            || !ItemStack::is_same_item_same_components(&target, &carried)
                            || !self.slots[i].may_pickup()
                        {
                            continue;
                        }
                        if pass == 0 && target.get_count() == target.get_max_stack_size() {
                            continue;
                        }
                        let space = carried.get_max_stack_size() - carried.get_count();
                        let mut remaining = target;
                        let taken = remaining.split(space.min(target.get_count()));
                        carried.grow(taken.get_count());
                        self.set_slot_item(
                            inventory,
                            i,
                            if remaining.is_empty() {
                                ItemStack::EMPTY
                            } else {
                                remaining
                            },
                        );
                    }
                }
                self.carried = carried;
            }
            // Deferred honestly: drag-distribute and
            // creative clone do nothing rather than fake.
            ContainerInput::QuickCraft | ContainerInput::Clone => {}
        }
        outcome
    }

    /// OG InventoryMenu.removed + AbstractContainerMenu
    /// .removed: result cleared, crafting grid and
    /// carried returned for place-back-or-drop.
    pub fn removed(&mut self) -> Vec<ItemStack> {
        self.result_slots.clear_content();
        let mut out = self.craft_slots.take_all();
        if !self.carried.is_empty() {
            out.push(self.carried);
            self.carried = ItemStack::EMPTY;
        }
        out
    }
}
