//! Port of `net/minecraft/client/gui/screens/ConfirmScreen`
//! (G1 subset) — TESTED_PARTIAL. Layout traced: vertical
//! LinearLayout spacing 8, centred: title StringWidget,
//! message (MultiLineTextWidget maxWidth width-50,
//! maxRows 15, centred), button row horizontal spacing 4
//! paddingTop 16 with default-width (150x20) yes/no
//! buttons. shouldCloseOnEsc false; Escape = callback
//! false. Delay ticker deferred (delete uses no delay).

use crate::net::minecraft::client::gui::components::button::Button;

pub const SPACING: i32 = 8;
pub const BUTTON_SPACING: i32 = 4;
pub const BUTTON_PADDING_TOP: i32 = 16;
pub const MESSAGE_MARGIN: i32 = 50;

/// (title y, message y, buttons) for a one-line message.
/// Multi-line wrapping is renderer-side; the menu layer
/// passes the wrapped line count.
pub fn layout(
    width: i32,
    height: i32,
    message_lines: usize,
    yes_key: &'static str,
    no_key: &'static str,
) -> (i32, i32, Vec<Button>) {
    let message_height = (message_lines.max(1) as i32) * 9;
    // title 9 + spacing + message + spacing + paddingTop
    // + buttons 20 (button row cell includes paddingTop).
    let total = 9 + SPACING + message_height + SPACING + BUTTON_PADDING_TOP + 20;
    let top = (height - total) / 2;
    let message_y = top + 9 + SPACING;
    let buttons_y = message_y + message_height + SPACING + BUTTON_PADDING_TOP;
    let total_button_width = 150 * 2 + BUTTON_SPACING;
    let x = width / 2 - total_button_width / 2;
    (
        top,
        message_y,
        vec![
            Button::new("confirm_yes", x, buttons_y, 150, 20, yes_key),
            Button::new("confirm_no", x + 154, buttons_y, 150, 20, no_key),
        ],
    )
}

pub fn should_close_on_esc() -> bool {
    false
}
