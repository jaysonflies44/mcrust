//! Port of `net/minecraft/world/inventory/ResultContainer` — G4, TESTED_PARTIAL. Decompiled
//! individually 2026-12-31 (tools/evidence_g4.py).
//! Single result stack; stays EMPTY while recipes are
//! deferred (honest empty result, never faked).
//! Recipe-used bookkeeping deferred.

use crate::net::minecraft::world::item::item_stack::ItemStack;

#[derive(Clone, Debug, Default)]
pub struct ResultContainer {
    item: ItemStack,
}

impl ResultContainer {
    pub fn new() -> Self {
        Self {
            item: ItemStack::EMPTY,
        }
    }
    pub fn get_item(&self) -> ItemStack {
        self.item
    }
    pub fn set_item(&mut self, stack: ItemStack) {
        self.item = stack;
    }
    pub fn clear_content(&mut self) {
        self.item = ItemStack::EMPTY;
    }
}
