//! Port of `net/minecraft/client/gui/components/inventory/SlotWidget` — G4, TESTED_PARTIAL.
//! Decompiled individually 2026-12-31
//! (tools/evidence_g4.py; highlight rechecked against
//! research/decompiled/g4 SlotWidget.java 2026-12-31).
//! G4 subset: 18x18 widget at slot.x+leftPos-1 /
//! slot.y+topPos-1, 16x16 item / empty icon at +1.
//! Hover/focus highlight is NOT a white fill: OG
//! extractSlotHighlight blits the 24x24 nine-slice
//! sprites container/slot_highlight_back (before the
//! item, white centre alpha 96/255) and
//! container/slot_highlight_front (after item +
//! decorations, alpha 32/255) at widget pos -3,-3.
//! The -2130706433 (0x80FFFFFF) fill is only the
//! quick-craft override tint (QUICK_CRAFT_TINT_COLOR),
//! drawn before the override item.
//! Narration and tooltip-provider machinery deferred;
//! tooltip shows the item name line (platform).

pub const WIDTH: i32 = 18;
pub const HEIGHT: i32 = 18;
pub const ITEM_SIZE: i32 = 16;
/// OG SLOT_HIGHLIGHT_BACK_SPRITE (24x24, border 4).
pub const SLOT_HIGHLIGHT_BACK_SPRITE: &str = "container/slot_highlight_back";
/// OG SLOT_HIGHLIGHT_FRONT_SPRITE (24x24, border 4).
pub const SLOT_HIGHLIGHT_FRONT_SPRITE: &str = "container/slot_highlight_front";
/// Highlight sprite size (blitSprite 24x24).
pub const HIGHLIGHT_SIZE: i32 = 24;
/// Quick-craft override tint -2130706433 (0x80FFFFFF);
/// not the hover highlight.
pub const QUICK_CRAFT_TINT_COLOR: i32 = -2130706433;

pub fn widget_pos(left_pos: i32, top_pos: i32, slot_x: i32, slot_y: i32) -> (i32, i32) {
    (slot_x + left_pos - 1, slot_y + top_pos - 1)
}
pub fn item_pos(left_pos: i32, top_pos: i32, slot_x: i32, slot_y: i32) -> (i32, i32) {
    (slot_x + left_pos, slot_y + top_pos)
}
/// Highlight sprite top-left: widget pos -3,-3, i.e.
/// item pos -4,-4 (extractSlotHighlight getX()-3).
pub fn highlight_pos(left_pos: i32, top_pos: i32, slot_x: i32, slot_y: i32) -> (i32, i32) {
    let (wx, wy) = widget_pos(left_pos, top_pos, slot_x, slot_y);
    (wx - 3, wy - 3)
}
