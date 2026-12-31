//! Port of `net/minecraft/world/item/ItemStack` — C1, TESTED_PARTIAL.
//!
//! Decompiled individually and bytecode-checked 2026-12-30. C1 ports
//! the count/identity core with exact OG semantics: isEmpty is
//! `this == EMPTY || item == Items.AIR || count <= 0`; getCount
//! returns 0 when empty; split takes min(amount, count);
//! copyWithCount on empty returns EMPTY; grow/shrink via setCount.
//! Item identity is the item registry id (AIR = 0). Deferred: data
//! components (PatchedDataComponentMap), codecs, use/interaction,
//! tooltip, damage, popTime/animation, transmuteCopy.

/// Items.AIR registry id.
pub const AIR_ITEM_ID: i32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemStack {
    item_id: i32,
    count: i32,
}

impl ItemStack {
    pub const EMPTY: ItemStack = ItemStack {
        item_id: AIR_ITEM_ID,
        count: 0,
    };

    pub fn new(item_id: i32, count: i32) -> Self {
        Self { item_id, count }
    }

    pub fn of(item_id: i32) -> Self {
        Self::new(item_id, 1)
    }

    pub fn is_empty(&self) -> bool {
        self.item_id == AIR_ITEM_ID || self.count <= 0
    }

    /// `getItem()` as registry id; empty stacks report AIR (typeHolder).
    pub fn get_item_id(&self) -> i32 {
        if self.is_empty() {
            AIR_ITEM_ID
        } else {
            self.item_id
        }
    }

    pub fn is_item(&self, item_id: i32) -> bool {
        self.get_item_id() == item_id
    }

    pub fn get_count(&self) -> i32 {
        if self.is_empty() {
            0
        } else {
            self.count
        }
    }

    pub fn count(&self) -> i32 {
        self.get_count()
    }

    pub fn set_count(&mut self, count: i32) {
        self.count = count;
    }

    pub fn limit_size(&mut self, max_stack_size: i32) {
        if !self.is_empty() && self.get_count() > max_stack_size {
            self.set_count(max_stack_size);
        }
    }

    pub fn grow(&mut self, amount: i32) {
        self.set_count(self.get_count() + amount);
    }

    pub fn shrink(&mut self, amount: i32) {
        self.grow(-amount);
    }

    pub fn split(&mut self, amount: i32) -> ItemStack {
        let real_amount = amount.min(self.get_count());
        let result = self.copy_with_count(real_amount);
        self.shrink(real_amount);
        result
    }

    pub fn copy(&self) -> ItemStack {
        if self.is_empty() {
            Self::EMPTY
        } else {
            *self
        }
    }

    pub fn copy_with_count(&self, count: i32) -> ItemStack {
        if self.is_empty() {
            return Self::EMPTY;
        }
        let mut copy = self.copy();
        copy.set_count(count);
        copy
    }

    pub fn copy_and_clear(&mut self) -> ItemStack {
        if self.is_empty() {
            return Self::EMPTY;
        }
        let result = self.copy();
        self.set_count(0);
        result
    }

    /// C7: OG getMaxStackSize reads the MAX_STACK_SIZE data
    /// component; starter block items carry the Item.Properties
    /// default 64 (evidence_c7.py). Components deferred.
    pub fn get_max_stack_size(&self) -> i32 {
        64
    }
    /// C7: OG consume(amount, owner): shrink unless the owner
    /// has infinite materials (creative).
    pub fn consume(&mut self, amount: i32, infinite_materials: bool) {
        if !infinite_materials {
            self.shrink(amount);
        }
    }
    /// C7: isSameItemSameComponents without components.
    pub fn is_same_item_same_components(a: &ItemStack, b: &ItemStack) -> bool {
        a.get_item_id() == b.get_item_id()
    }
    /// `matches(a, b)` without components: count + item identity.
    pub fn matches(a: &ItemStack, b: &ItemStack) -> bool {
        a.get_count() == b.get_count() && a.get_item_id() == b.get_item_id()
    }
}

impl Default for ItemStack {
    fn default() -> Self {
        Self::EMPTY
    }
}
