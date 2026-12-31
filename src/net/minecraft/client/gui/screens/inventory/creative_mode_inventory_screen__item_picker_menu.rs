//! Port of
//! `CreativeModeInventoryScreen$ItemPickerMenu` — G5,
//! TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-31 (tools/evidence_g5.py).
//!
//! OG construction: 45 CustomCreativeSlots (9x5) at
//! (9+x*18, 18+y*18) backed by the static 45-slot
//! CONTAINER, then addInventoryHotbarSlots(inventory,
//! 9, 112). items is the current tab/search/hotbar
//! list; scrollTo copies the visible 45 into CONTAINER.
//! quickMoveStack on a hotbar slot clears it (creative
//! delete), canTakeItemForPickAll/canDragTo exclude the
//! creative container, carried delegates to inventoryMenu
//! (folded: caller passes the InventoryMenu carried).
//! Survival-tab slot replacement (SlotWrapper list +
//! destroy slot) lives in the screen module.

use crate::net::minecraft::world::item::item_stack::ItemStack;

pub const NUM_ROWS: usize = 5;
pub const NUM_COLS: usize = 9;
pub const GRID_SLOTS: usize = NUM_ROWS * NUM_COLS;
pub const HOTBAR_SLOTS: usize = 9;
/// Picker menu slot count: 45 grid + 9 hotbar.
pub const SLOT_COUNT: usize = GRID_SLOTS + HOTBAR_SLOTS;

/// One picker entry. `locked` is the OG
/// CREATIVE_SLOT_LOCK component on saved-hotbar
/// placeholders (CustomCreativeSlot.mayPickup false);
/// starter stacks carry no other components.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PickerEntry {
    pub stack: ItemStack,
    pub locked: bool,
}

impl PickerEntry {
    pub fn new(stack: ItemStack) -> Self {
        Self {
            stack,
            locked: false,
        }
    }
    pub const EMPTY: PickerEntry = PickerEntry {
        stack: ItemStack::EMPTY,
        locked: false,
    };
}

#[derive(Clone, Debug, Default)]
pub struct ItemPickerMenu {
    pub items: Vec<PickerEntry>,
}

impl ItemPickerMenu {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Grid slot position (menu index 0..45).
    pub fn grid_slot_pos(index: usize) -> (i32, i32) {
        let x = (index % NUM_COLS) as i32;
        let y = (index / NUM_COLS) as i32;
        (9 + x * 18, 18 + y * 18)
    }
    /// Hotbar slot position (menu index 45..54,
    /// addInventoryHotbarSlots at 9,112).
    pub fn hotbar_slot_pos(index: usize) -> (i32, i32) {
        (9 + (index - GRID_SLOTS) as i32 * 18, 112)
    }
    pub fn slot_pos(index: usize) -> (i32, i32) {
        if index < GRID_SLOTS {
            Self::grid_slot_pos(index)
        } else {
            Self::hotbar_slot_pos(index)
        }
    }

    /// OG calculateRowCount: positiveCeilDiv(items,9)-5.
    pub fn calculate_row_count(&self) -> i32 {
        (self.items.len() as i32 + NUM_COLS as i32 - 1) / NUM_COLS as i32 - NUM_ROWS as i32
    }
    /// OG getRowIndexForScroll:
    /// max((int)(scrollOffs*rowCount+0.5), 0).
    pub fn get_row_index_for_scroll(&self, scroll_offs: f32) -> i32 {
        ((scroll_offs * self.calculate_row_count() as f32 + 0.5) as i32).max(0)
    }
    /// OG getScrollForRowIndex: clamp(row/rowCount,0,1).
    /// Row count <= 0 (cannot scroll) yields 0 in McRust;
    /// OG divides by zero to NaN then clamps — unreachable
    /// through canScroll-gated callers.
    pub fn get_scroll_for_row_index(&self, row_index: i32) -> f32 {
        let rows = self.calculate_row_count();
        if rows <= 0 {
            return 0.0;
        }
        (row_index as f32 / rows as f32).clamp(0.0, 1.0)
    }
    /// OG subtractInputFromScroll:
    /// clamp(scrollOffs - input/rowCount, 0, 1).
    pub fn subtract_input_from_scroll(&self, scroll_offs: f32, input: f64) -> f32 {
        let rows = self.calculate_row_count();
        if rows <= 0 {
            return 0.0;
        }
        (scroll_offs - (input / rows as f64) as f32).clamp(0.0, 1.0)
    }
    /// OG scrollTo: visible grid contents for scrollOffs
    /// (the CONTAINER copy, returned here).
    pub fn scroll_to(&self, scroll_offs: f32) -> [PickerEntry; GRID_SLOTS] {
        let row = self.get_row_index_for_scroll(scroll_offs);
        let mut out = [PickerEntry::EMPTY; GRID_SLOTS];
        for y in 0..NUM_ROWS {
            for x in 0..NUM_COLS {
                let slot = x + (y + row as usize) * NUM_COLS;
                if slot < self.items.len() {
                    out[x + y * NUM_COLS] = self.items[slot];
                }
            }
        }
        out
    }
    /// OG canScroll: items.size() > 45.
    pub fn can_scroll(&self) -> bool {
        self.items.len() > GRID_SLOTS
    }
    pub fn still_valid(&self) -> bool {
        true
    }
}
