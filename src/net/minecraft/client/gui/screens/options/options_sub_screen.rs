//! Port of `...options.OptionsSubScreen` (G2 subset) —
//! TESTED_PARTIAL. HeaderAndFooterLayout default 33/33,
//! title header centred, OptionsList contents, footer
//! Done 200x20 (CommonComponents.GUI_DONE) returning to
//! lastScreen; removed() saves options. Narrator button
//! active=isActive (false here: present-but-disabled).

use crate::net::minecraft::client::gui::components::button::Button;

pub const HEADER_HEIGHT: i32 = 33;
pub const FOOTER_HEIGHT: i32 = 33;
pub const DONE_WIDTH: i32 = 200;

pub fn title_y() -> i32 {
    (HEADER_HEIGHT - 9) / 2
}

pub fn done_button(width: i32, height: i32) -> Button {
    Button::new(
        "done",
        width / 2 - DONE_WIDTH / 2,
        height - FOOTER_HEIGHT + (FOOTER_HEIGHT - 20) / 2,
        DONE_WIDTH,
        20,
        "gui.done",
    )
}

/// Footer row of 150-wide buttons, spacing 8, centred.
pub fn footer_row(
    width: i32,
    height: i32,
    specs: &[(&'static str, &'static str, bool)],
) -> Vec<Button> {
    let total = specs.len() as i32 * 150 + (specs.len() as i32 - 1) * 8;
    let mut x = width / 2 - total / 2;
    let y = height - FOOTER_HEIGHT + (FOOTER_HEIGHT - 20) / 2;
    specs
        .iter()
        .map(|(id, label, disabled)| {
            let b = Button::new(id, x, y, 150, 20, label);
            x += 158;
            if *disabled {
                b.disabled()
            } else {
                b
            }
        })
        .collect()
}
