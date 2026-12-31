//! Port of `net/minecraft/client/gui/screens/DeathScreen`
//! — G3, TESTED_PARTIAL (tools/evidence_g3.py). Exact OG
//! layout: title deathScreen.title ("You Died!") scaled
//! 2x centred at y 30, cause of death centred at y 85,
//! deathScreen.score.value ("Score: %s", value yellow)
//! centred at y 100, Respawn (deathScreen.respawn) button
//! 200x20 at (width/2-100, height/4+72), Title Screen
//! (deathScreen.titleScreen) 200x20 at height/4+96, both
//! inactive until delayTicker reaches 20 ticks.
//! shouldCloseOnEsc false, isPauseScreen false (the world
//! keeps ticking behind it in OG; in-process the death
//! screen freezes player input, stated). Background is
//! the OG red gradient fillGradient(0x60500000 ->
//! 0xA0803030 as signed ints 1615855616 / -1602211792).
//! Hardcore title/spectate variants ported as layout;
//! hardcore worlds remain present-but-disabled (G1), so
//! the hardcore branch is unreachable in G3. Title-screen
//! exit goes through the OG TitleConfirmScreen confirm
//! (deathScreen.quit.confirm, 20-tick delay; cancel =
//! respawn) — menu layer owns the flow.

use crate::net::minecraft::client::gui::components::button::Button;

pub const TITLE_SCALE: i32 = 2;
pub const TITLE_Y: i32 = 30;
pub const CAUSE_Y: i32 = 85;
pub const SCORE_Y: i32 = 100;
pub const BUTTON_WIDTH: i32 = 200;
pub const BUTTON_HEIGHT: i32 = 20;
pub const RESPAWN_Y_OFFSET: i32 = 72;
pub const TITLE_Y_OFFSET: i32 = 96;
/// OG delayTicker threshold: buttons activate at tick 20.
pub const BUTTON_DELAY_TICKS: i32 = 20;
/// OG extractDeathBackground gradient colours (ARGB).
pub const BACKGROUND_TOP_ARGB: i32 = 1615855616;
pub const BACKGROUND_BOTTOM_ARGB: i32 = -1602211792;

pub fn title_key(hardcore: bool) -> &'static str {
    if hardcore {
        "deathScreen.title.hardcore"
    } else {
        "deathScreen.title"
    }
}
pub fn respawn_key(hardcore: bool) -> &'static str {
    if hardcore {
        "deathScreen.spectate"
    } else {
        "deathScreen.respawn"
    }
}
pub const TITLE_SCREEN_KEY: &str = "deathScreen.titleScreen";
pub const SCORE_KEY: &str = "deathScreen.score.value";
pub const QUIT_CONFIRM_KEY: &str = "deathScreen.quit.confirm";

pub fn should_close_on_esc() -> bool {
    false
}
pub fn is_pause_screen() -> bool {
    false
}

/// OG init() buttons; `delay_ticker` gates active exactly
/// as setButtonsActive(delayTicker == 20 in tick()).
pub fn buttons(gui_width: i32, gui_height: i32, hardcore: bool, delay_ticker: i32) -> Vec<Button> {
    let active = delay_ticker >= BUTTON_DELAY_TICKS;
    let mut respawn = Button::new(
        "death_respawn",
        gui_width / 2 - 100,
        gui_height / 4 + RESPAWN_Y_OFFSET,
        BUTTON_WIDTH,
        BUTTON_HEIGHT,
        respawn_key(hardcore),
    );
    let mut title = Button::new(
        "death_title",
        gui_width / 2 - 100,
        gui_height / 4 + TITLE_Y_OFFSET,
        BUTTON_WIDTH,
        BUTTON_HEIGHT,
        TITLE_SCREEN_KEY,
    );
    if !active {
        respawn = respawn.disabled();
        title = title.disabled();
    }
    vec![respawn, title]
}
