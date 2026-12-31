//! Port of `net.minecraft.client.gui.components.ItemTabButton`
//! — G5, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-31 (tools/evidence_g5.py).
//! Subset: ITEM_SIZE 16 icon centred in the tab button
//! with iconYOffset, tooltip = tab display name
//! (Tooltip.create(message)). Squeeze animation
//! (ANIMATION_TIME 15, scale 0.1) deferred.

pub const ITEM_SIZE: i32 = 16;
pub const ANIMATION_TIME: f32 = 15.0;
pub const ANIMATION_SCALE: f32 = 0.1;

/// Icon position inside a tab button rect.
pub fn icon_pos(x: i32, y: i32, width: i32, height: i32, icon_y_offset: i32) -> (i32, i32) {
    (
        x + (width - ITEM_SIZE) / 2,
        y + (height - ITEM_SIZE) / 2 + icon_y_offset,
    )
}
