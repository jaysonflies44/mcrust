//! Port of `net/minecraft/world/entity/player/Inventory` — C7,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30 (tools/evidence_c7.py): INVENTORY_SIZE 36,
//! SELECTION_SIZE 9, equipment slots 36..42, container size 43,
//! add() ordering selected -> offhand -> 0..35 -> first free,
//! max stack min(99, item max). Deferred: codecs/NBT (C9),
//! menu sync, armor/body/saddle behaviour beyond slot storage,
//! dropAll, replaceWith.

use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::entity::item::item_entity::ItemEntity;
use crate::net::minecraft::world::item::item_stack::ItemStack;
use crate::net::minecraft::world::phys::vec3::Vec3;

pub const INVENTORY_SIZE: usize = 36;
pub const SELECTION_SIZE: usize = 9;
pub const SLOT_OFFHAND: usize = 40;
/// OG Inventory.SLOT_BODY_ARMOR / SLOT_SADDLE (H audit).
pub const SLOT_BODY_ARMOR: usize = 41;
pub const SLOT_SADDLE: usize = 42;
/// OG Inventory.POP_TIME_DURATION.
pub const POP_TIME_DURATION: i32 = 5;
pub const CONTAINER_SIZE: usize = 43;

#[derive(Clone, Debug)]
pub struct Inventory {
    items: [ItemStack; INVENTORY_SIZE],
    equipment: [ItemStack; 7], // slots 36..42
    selected: usize,
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new()
    }
}

impl Inventory {
    pub fn new() -> Self {
        Self {
            items: [ItemStack::EMPTY; INVENTORY_SIZE],
            equipment: [ItemStack::EMPTY; 7],
            selected: 0,
        }
    }
    pub fn get_selected_slot(&self) -> usize {
        self.selected
    }
    /// OG setSelectedSlot: throws IllegalArgumentException
    /// ("Invalid selected slot") outside 0..8 — panic here.
    pub fn set_selected_slot(&mut self, slot: usize) {
        assert!(slot < SELECTION_SIZE, "Invalid selected slot");
        self.selected = slot;
    }
    pub fn get_selected_item(&self) -> ItemStack {
        self.items[self.selected]
    }
    pub fn get_item(&self, slot: usize) -> ItemStack {
        if slot < INVENTORY_SIZE {
            self.items[slot]
        } else if slot < CONTAINER_SIZE {
            self.equipment[slot - INVENTORY_SIZE]
        } else {
            ItemStack::EMPTY
        }
    }
    pub fn set_item(&mut self, slot: usize, stack: ItemStack) {
        if slot < INVENTORY_SIZE {
            self.items[slot] = stack;
        } else if slot < CONTAINER_SIZE {
            self.equipment[slot - INVENTORY_SIZE] = stack;
        }
    }
    pub fn get_container_size(&self) -> usize {
        CONTAINER_SIZE
    }
    pub fn get_max_stack_size(&self, stack: &ItemStack) -> i32 {
        99.min(stack.get_max_stack_size())
    }
    fn has_remaining_space(&self, existing: &ItemStack, incoming: &ItemStack) -> bool {
        !existing.is_empty()
            && ItemStack::is_same_item_same_components(existing, incoming)
            && existing.get_count() < self.get_max_stack_size(existing)
    }
    fn get_slot_with_remaining_space(&self, stack: &ItemStack) -> Option<usize> {
        if self.has_remaining_space(&self.get_selected_item(), stack) {
            return Some(self.selected);
        }
        if self.has_remaining_space(&self.equipment[SLOT_OFFHAND - INVENTORY_SIZE], stack) {
            return Some(SLOT_OFFHAND);
        }
        (0..INVENTORY_SIZE).find(|&i| self.has_remaining_space(&self.items[i], stack))
    }
    fn get_free_slot(&self) -> Option<usize> {
        (0..INVENTORY_SIZE).find(|&i| self.items[i].is_empty())
    }
    /// OG add(stack): merge into remaining-space slot, else
    /// first free slot; returns true when fully added. Leftover
    /// stays in `stack` (caller drops/deletes per mode rules).
    pub fn add(&mut self, stack: &mut ItemStack) -> bool {
        if stack.is_empty() {
            return false;
        }
        loop {
            let slot = match self.get_slot_with_remaining_space(stack) {
                Some(s) => Some(s),
                None => self.get_free_slot(),
            };
            let Some(slot) = slot else {
                return false;
            };
            let mut existing = self.get_item(slot);
            if existing.is_empty() {
                let moved = stack.get_count().min(self.get_max_stack_size(stack));
                self.set_item(slot, stack.copy_with_count(moved));
                stack.shrink(moved);
            } else {
                let space = self.get_max_stack_size(&existing) - existing.get_count();
                let moved = space.min(stack.get_count());
                existing.grow(moved);
                self.set_item(slot, existing);
                stack.shrink(moved);
            }
            if stack.is_empty() {
                return true;
            }
        }
    }
    /// Consume from the selected stack (placement).
    pub fn consume_selected(&mut self, amount: i32, infinite_materials: bool) {
        let mut stack = self.items[self.selected];
        stack.consume(amount, infinite_materials);
        self.items[self.selected] = if stack.is_empty() {
            ItemStack::EMPTY
        } else {
            stack
        };
    }
    /// OG Inventory.isEmpty: items AND equipment slots.
    pub fn is_empty(&self) -> bool {
        self.items.iter().all(|s| s.is_empty()) && self.equipment.iter().all(|s| s.is_empty())
    }

    /// H OG Inventory.dropAll (Player.dropEquipment on
    /// death, keepInventory false): every non-empty
    /// main slot 0..35 in order, then equipment
    /// (EntityEquipment.dropAll, EquipmentSlot order =
    /// our slots 36..42), each through
    /// createItemStackToDrop(stack, randomly=true,
    /// thrownFromHand=false) — eyeY-0.3, pickupDelay
    /// 40, pow = rand*0.5, dir = rand*2PI scatter
    /// (ItemEntity::dropped_randomly). Slots cleared
    /// as they drop. Vanishing-curse destruction is
    /// deferred (no enchantments).
    pub fn drop_all(&mut self, eye: Vec3, random: &mut dyn RandomSource) -> Vec<ItemEntity> {
        let mut drops = Vec::new();
        for slot in 0..CONTAINER_SIZE {
            let stack = self.get_item(slot);
            if stack.is_empty() {
                continue;
            }
            let pow_rand = random.next_float();
            let dir_rand = random.next_float();
            drops.push(ItemEntity::dropped_randomly(eye, stack, pow_rand, dir_rand));
            self.set_item(slot, ItemStack::EMPTY);
        }
        drops
    }
}
