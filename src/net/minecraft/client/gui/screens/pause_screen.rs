//! Port of `net/minecraft/client/gui/screens/PauseScreen` — G4, TESTED_PARTIAL. Decompiled
//! individually + bytecode-checked 2026-12-31
//! (tools/evidence_g4.py); C8/G2 subset superseded.
//!
//! Exact OG 26.4.1 singleplayer composition
//! (createPauseMenu): title menu.game at y=40
//! (showPauseMenu), GridLayout 2 columns, default
//! cell padding (4,4,4,0), FrameLayout align
//! (0.5, 0.25). Rows:
//! (1) Back to Game 204 wide, paddingTop 50
//! (2) Advancements 98 | Statistics 98
//! (3) centred icon row (spacing 4): friends 20,
//!    Other Players 20 (pause_menu/other_players
//!    16), Report Bugs 20 (pause_menu/bug 13),
//!    Give Feedback 20 (pause_menu/feedback 20)
//! (4) Options 98 | World Options 98 (level != null)
//! (5) Save and Quit to Title 204
//!    (disconnectButtonLabel(isLocalServer))
//! There is NO Open to LAN button in 26.4.1
//! PauseScreen (verified; LAN lives in
//! WorldOptionsScreen, present-but-disabled G2) and
//! no custom-dialog row in vanilla singleplayer
//! (pause_screen_additions dialog absent).
//! Advancements/Statistics/friends/report/feedback
//! are present-but-disabled (systems/external links
//! absent, Jayson G1 rule); Other Players is
//! disabled exactly as OG singleplayer
//! (!isMultiplayerServer). Back/Options/World
//! Options/Save & Quit functional.

use crate::net::minecraft::client::gui::components::button::Button;
use crate::net::minecraft::client::gui::components::common_buttons;

pub const COLUMNS: i32 = 2;
pub const MENU_PADDING_TOP: i32 = 50;
pub const BUTTON_PADDING: i32 = 4;
pub const BUTTON_WIDTH_FULL: i32 = 204;
pub const BUTTON_WIDTH_HALF: i32 = 98;
pub const TITLE_Y: i32 = 40;
pub const GAME_KEY: &str = "menu.game";
pub const PAUSED_KEY: &str = "menu.paused";
pub const OTHER_PLAYERS_SPRITE: &str = "pause_menu/other_players";
pub const SEND_FEEDBACK_SPRITE: &str = "pause_menu/feedback";
pub const REPORT_BUGS_SPRITE: &str = "pause_menu/bug";
/// Grid total: 2 columns x (98+8) = 212 wide;
/// rows 70 + 24*4 = 166 high.
pub const GRID_WIDTH: i32 = 212;
pub const GRID_HEIGHT: i32 = 166;

pub fn grid_origin(width: i32, height: i32) -> (i32, i32) {
    (
        (width - GRID_WIDTH) / 2,
        ((height - GRID_HEIGHT) as f32 * 0.25) as i32,
    )
}

pub fn buttons(width: i32, height: i32) -> Vec<Button> {
    let (gx, gy) = grid_origin(width, height);
    let x_full = gx + BUTTON_PADDING;
    let x_right = gx + 106 + BUTTON_PADDING;
    let y0 = gy + MENU_PADDING_TOP;
    let row = |i: i32| y0 + i * 24;
    // Icon row: 4x20 + 3x4 spacing = 92, centred in
    // the 212-wide spanning cell.
    let icon_x = gx + (GRID_WIDTH - 92) / 2;
    let icon_y = row(2);
    vec![
        Button::new(
            "return_to_game",
            x_full,
            row(0),
            BUTTON_WIDTH_FULL,
            20,
            "menu.returnToGame",
        ),
        Button::new(
            "advancements",
            x_full,
            row(1),
            BUTTON_WIDTH_HALF,
            20,
            "gui.advancements",
        )
        .disabled(),
        Button::new(
            "statistics",
            x_right,
            row(1),
            BUTTON_WIDTH_HALF,
            20,
            "gui.stats",
        )
        .disabled(),
        // Friends: OG active when available; no friends
        // system here, present-but-disabled.
        common_buttons::friends(icon_x, icon_y, 20, false),
        Button::icon_only(
            "other_players",
            icon_x + 24,
            icon_y,
            20,
            "menu.other_players",
            OTHER_PLAYERS_SPRITE,
            16,
        )
        .disabled(),
        Button::icon_only(
            "report_bugs",
            icon_x + 48,
            icon_y,
            20,
            "menu.reportBugs",
            REPORT_BUGS_SPRITE,
            13,
        )
        .disabled(),
        Button::icon_only(
            "send_feedback",
            icon_x + 72,
            icon_y,
            20,
            "menu.sendFeedback",
            SEND_FEEDBACK_SPRITE,
            20,
        )
        .disabled(),
        Button::new(
            "options",
            x_full,
            row(3),
            BUTTON_WIDTH_HALF,
            20,
            "menu.options",
        ),
        Button::new(
            "world_options",
            x_right,
            row(3),
            BUTTON_WIDTH_HALF,
            20,
            "options.worldOptions.button",
        ),
        Button::new(
            "quit_to_title",
            x_full,
            row(4),
            BUTTON_WIDTH_FULL,
            20,
            "menu.returnToMenu",
        ),
    ]
}
