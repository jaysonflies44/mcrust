//! Port of `net/minecraft/client/gui/components/SpriteIconButton`
//! (G1 subset) — TESTED_PARTIAL. ICON_ONLY display state and
//! centred icon geometry only (extractCenteredSprite);
//! TEXT_ONLY / TEXT_AND_ICON, loading state, narration and
//! tooltips deferred. ICON_MARGIN 2 traced.

pub const ICON_MARGIN: i32 = 2;

/// Centred icon position inside a widget rect.
pub fn centered_icon_pos(x: i32, y: i32, width: i32, height: i32, icon_size: i32) -> (i32, i32) {
    (x + (width - icon_size) / 2, y + (height - icon_size) / 2)
}
