//! Port of `net/minecraft/client/gui/components/EditBox`
//! (G1 subset) — TESTED_PARTIAL. Text-field widget geometry
//! and hint semantics only: widget/text_field[_highlighted]
//! sprites (200x20, nine_slice border 1), value left-aligned,
//! hint shown when empty (SelectWorld search hint
//! gui.selectWorld.search, seed hint selectWorld.seedInfo).
//! Caret/selection/IME editing deferred: text entry uses the
//! existing Android keyboard dialog (platform adaptation,
//! stated in KNOWN_DIFFERENCES).

use super::button::Button;

pub const SPRITE: &str = "widget/text_field";
pub const SPRITE_HIGHLIGHTED: &str = "widget/text_field_highlighted";
pub const NINE_SLICE_BORDER: i32 = 1;
/// Text inset from the field's left edge (platform-drawn
/// subset of OG EditBox text x = getX + 4).
pub const TEXT_INSET: i32 = 4;

pub fn edit_box(
    id: &'static str,
    x: i32,
    y: i32,
    width: i32,
    value: String,
    hint_key: Option<&'static str>,
) -> Button {
    Button::text_field(id, x, y, width, value, hint_key)
}
