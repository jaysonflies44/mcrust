//! Port of
//! `net/minecraft/client/gui/screens/DeathScreen$TitleConfirmScreen`
//! — G3, TESTED_PARTIAL (tools/evidence_g3.py). OG is a
//! ConfirmScreen subclass: title deathScreen.quit.confirm,
//! empty message, yes = deathScreen.titleScreen, no =
//! deathScreen.respawn, setDelay(20) before buttons
//! activate; callback false respawns and closes. Layout
//! is ConfirmScreen's (confirm_screen::layout); the menu
//! layer owns the flow (AppScreen::ConfirmDeathTitle).

use super::confirm_screen;
use super::death_screen;
use crate::net::minecraft::client::gui::components::button::Button;

pub const TITLE_KEY: &str = death_screen::QUIT_CONFIRM_KEY;
pub const DELAY_TICKS: i32 = 20;

pub fn buttons(gui_width: i32, gui_height: i32, delay_ticker: i32) -> Vec<Button> {
    let buttons = confirm_screen::layout(
        gui_width,
        gui_height,
        1,
        death_screen::TITLE_SCREEN_KEY,
        death_screen::respawn_key(false),
    )
    .2;
    if delay_ticker < DELAY_TICKS {
        buttons.into_iter().map(|b| b.disabled()).collect()
    } else {
        buttons
    }
}
