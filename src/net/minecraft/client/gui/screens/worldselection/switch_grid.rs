//! Port of `...worldselection.SwitchGrid` (G1 subset) —
//! TESTED_PARTIAL. Builder(width): two columns
//! (width-44 label, 44 switch), rowSpacing 4, switches are
//! onOffBuilder displayOnlyValue CycleButtons 44x20 with
//! the label StringWidget left-aligned vertically centred
//! and the switch right-aligned. Info-underneath variant
//! deferred (WorldTab uses tooltip info instead).

use crate::net::minecraft::client::gui::components::button::Button;
use crate::net::minecraft::client::gui::components::cycle_button;

pub const DEFAULT_SWITCH_BUTTON_WIDTH: i32 = 44;
pub const ROW_SPACING: i32 = 4;
pub const SWITCH_HEIGHT: i32 = 20;

/// One switch row: (label x, switch button). Label text is
/// drawn by the platform renderer at label_x, row_y+6
/// (StringWidget height 9 centred in the 20-high row).
pub fn switch_row(
    id: &'static str,
    grid_x: i32,
    grid_width: i32,
    row_y: i32,
    value: bool,
    active: bool,
) -> (i32, Button) {
    let button = cycle_button::on_off_button(
        id,
        grid_x + grid_width - DEFAULT_SWITCH_BUTTON_WIDTH,
        row_y,
        DEFAULT_SWITCH_BUTTON_WIDTH,
        value,
    );
    (grid_x, if active { button } else { button.disabled() })
}
