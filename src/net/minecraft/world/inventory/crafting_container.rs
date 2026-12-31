//! Port of `net/minecraft/world/inventory/CraftingContainer` — G4, TESTED_PARTIAL.
//! Decompiled individually 2026-12-31
//! (tools/evidence_g4.py). G4 subset: width/height +
//! grid storage contract for the 2x2 inventory grid.
//! Recipe matching (getItem / fillStackedContents)
//! deferred with recipes; grid items are real and
//! movable, result stays empty honest.

use crate::net::minecraft::world::item::item_stack::ItemStack;

#[derive(Clone, Debug)]
pub struct CraftingContainer {
    pub width: usize,
    pub height: usize,
    items: Vec<ItemStack>,
}

impl CraftingContainer {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            items: vec![ItemStack::EMPTY; width * height],
        }
    }
    pub fn get_width(&self) -> usize {
        self.width
    }
    pub fn get_height(&self) -> usize {
        self.height
    }
    pub fn get_container_size(&self) -> usize {
        self.items.len()
    }
    pub fn get_item(&self, slot: usize) -> ItemStack {
        self.items.get(slot).copied().unwrap_or(ItemStack::EMPTY)
    }
    pub fn set_item(&mut self, slot: usize, stack: ItemStack) {
        if let Some(cell) = self.items.get_mut(slot) {
            *cell = stack;
        }
    }
    pub fn clear_content(&mut self) {
        self.items.fill(ItemStack::EMPTY);
    }
    /// OG removed(): grid contents return to the player
    /// (clearContainer). Returns the stacks so the
    /// caller can placeItemBackInInventory / drop.
    pub fn take_all(&mut self) -> Vec<ItemStack> {
        let out: Vec<ItemStack> = self
            .items
            .iter()
            .copied()
            .filter(|s| !s.is_empty())
            .collect();
        self.clear_content();
        out
    }
}
