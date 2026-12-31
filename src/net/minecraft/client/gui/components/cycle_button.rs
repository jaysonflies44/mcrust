//! Port of `net/minecraft/client/gui/components/CycleButton`
//! and AbstractCycleButton (G1 subset) — TESTED_PARTIAL.
//! NAME_AND_VALUE label via CommonComponents.optionNameValue
//! (options.generic_value "%s: %s"); onOffBuilder values
//! [true, false] with options.on/options.off; cycling wraps
//! in list order (getCycledValue). Alt-list (shift) selector,
//! narration, tooltips and sprite supplier deferred.

use super::button::Button;

pub const OPTION_ON_KEY: &str = "options.on";
pub const OPTION_OFF_KEY: &str = "options.off";

/// A NAME_AND_VALUE cycle button widget.
pub fn cycle_button(
    id: &'static str,
    x: i32,
    y: i32,
    width: i32,
    name_key: &str,
    value_key: &'static str,
) -> Button {
    Button::new(id, x, y, width, 20, name_key).with_value_key(value_key)
}

/// onOffBuilder displayOnlyValue widget (SwitchGrid switch):
/// value only, no name.
pub fn on_off_button(id: &'static str, x: i32, y: i32, width: i32, value: bool) -> Button {
    Button::new(
        id,
        x,
        y,
        width,
        20,
        if value { OPTION_ON_KEY } else { OPTION_OFF_KEY },
    )
}

/// Index after one cycle click, wrapping (OG list order).
pub fn cycled_index(index: usize, count: usize) -> usize {
    if count == 0 {
        0
    } else {
        (index + 1) % count
    }
}
