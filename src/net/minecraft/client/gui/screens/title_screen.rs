//! Traces `net/minecraft/client/gui/screens/TitleScreen`.
//! TESTED_PARTIAL (C8+G1 subset; parity NOT_STARTED).
//! G1 exact-OG normal menu (tools/evidence_g1.py):
//! topPos = height/4+48, spacing 24; Singleplayer,
//! Multiplayer (menu.multiplayer), Minecraft Realms
//! (menu.online) 200x20 rows; then +24 icon row of three
//! 20x20 buttons (friends, language, accessibility) spaced
//! 4, total width 3*20+2*4=68 centred
//! (getHorizontalPosition); then +24 Options 98x20 at
//! width/2-100 and Quit 98x20 at width/2+2; copyright
//! PlainTextButton right-2 at height-10; version text
//! (2, height-10). Multiplayer/Realms/friends are present-but-disabled
//! (no such systems; language/accessibility enabled G2;
//! Jayson G1 rule, never faked). Logo is own "McRust" text
//! (not the Mojang logo); splash from OG splashes.txt;
//! panorama substitute as C8 stated. Demo menu, fade-in,
//! Realms notifications and the IDE test-world button are
//! not the normal menu and stay deferred.

use crate::net::minecraft::client::gui::components::button::Button;
use crate::net::minecraft::client::gui::components::common_buttons;

pub const TITLE_KEY: &str = "narrator.screen.title";
pub const COPYRIGHT_KEY: &str = "title.credits";
pub const SPACING: i32 = 24;
pub const BUTTON_WIDTH: i32 = 200;
pub const BUTTON_HEIGHT: i32 = 20;
pub const ICON_BUTTON_WIDTH: i32 = 20;
pub const ICON_ROW_COUNT: i32 = 3;
pub const ICON_ROW_GAP: i32 = 4;

pub fn is_pause_screen() -> bool {
    false
}
pub fn should_close_on_esc() -> bool {
    false
}
pub fn top_pos(height: i32) -> i32 {
    height / 4 + 48
}
/// OG getHorizontalPosition(currentButton 1-based, 3, 20).
pub fn icon_row_x(width: i32, current_button: i32) -> i32 {
    let total_width = ICON_ROW_COUNT * ICON_BUTTON_WIDTH + (ICON_ROW_COUNT - 1) * ICON_ROW_GAP;
    width / 2 - total_width / 2 + (current_button - 1) * (ICON_BUTTON_WIDTH + ICON_ROW_GAP)
}

/// Full OG normal-menu button set in OG creation order.
/// Disabled: multiplayer, realms, friends
/// (present-but-nonfunctional, G1 rule). Language and
/// accessibility open their OG screens (G2).
pub fn buttons(width: i32, height: i32) -> Vec<Button> {
    let top = top_pos(height);
    let x = width / 2 - 100;
    let icon_y = top + SPACING * 3;
    let options_y = icon_y + SPACING;
    vec![
        Button::new(
            "singleplayer",
            x,
            top,
            BUTTON_WIDTH,
            BUTTON_HEIGHT,
            "menu.singleplayer",
        ),
        Button::new(
            "multiplayer",
            x,
            top + SPACING,
            BUTTON_WIDTH,
            BUTTON_HEIGHT,
            "menu.multiplayer",
        )
        .disabled(),
        Button::new(
            "realms",
            x,
            top + SPACING * 2,
            BUTTON_WIDTH,
            BUTTON_HEIGHT,
            "menu.online",
        )
        .disabled(),
        common_buttons::friends(icon_row_x(width, 1), icon_y, ICON_BUTTON_WIDTH, false),
        common_buttons::language(icon_row_x(width, 2), icon_y, ICON_BUTTON_WIDTH),
        common_buttons::accessibility(icon_row_x(width, 3), icon_y, ICON_BUTTON_WIDTH),
        Button::new("options", x, options_y, 98, BUTTON_HEIGHT, "menu.options"),
        Button::new(
            "quit",
            width / 2 + 2,
            options_y,
            98,
            BUTTON_HEIGHT,
            "menu.quit",
        ),
    ]
}

pub fn version_pos(height: i32) -> (i32, i32) {
    (2, height - 10)
}
pub fn copyright_x(width: i32, copyright_width: i32) -> i32 {
    width - copyright_width - 2
}
