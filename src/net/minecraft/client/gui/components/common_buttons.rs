//! Port of `net/minecraft/client/gui/components/CommonButtons`
//! (G1 subset) — TESTED_PARTIAL. Decompiled individually
//! 2026-12-31 (tools/evidence_g1.py): language icon
//! icon/language 15x15, accessibility icon/accessibility
//! 15x15, friends via FriendsButton. Tooltip/narration keys
//! recorded; tooltip rendering deferred.

use super::button::Button;
use super::friends_button;

pub const LANGUAGE_ICON: &str = "icon/language";
pub const ACCESSIBILITY_ICON: &str = "icon/accessibility";
pub const ICON_SIZE: i32 = 15;

pub fn language(x: i32, y: i32, width: i32) -> Button {
    Button::icon_only(
        "language",
        x,
        y,
        width,
        "options.language",
        LANGUAGE_ICON,
        ICON_SIZE,
    )
}
pub fn accessibility(x: i32, y: i32, width: i32) -> Button {
    Button::icon_only(
        "accessibility",
        x,
        y,
        width,
        "options.accessibility",
        ACCESSIBILITY_ICON,
        ICON_SIZE,
    )
}
pub fn friends(x: i32, y: i32, width: i32, available: bool) -> Button {
    friends_button::friends_button(x, y, width, available)
}
