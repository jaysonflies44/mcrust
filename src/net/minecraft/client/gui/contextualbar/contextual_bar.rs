//! Port of
//! `net/minecraft/client/gui/contextualbar/ContextualBar`
//! — G3, TESTED_PARTIAL (tools/evidence_g3.py). The bar
//! strip above the hotbar: WIDTH 182, HEIGHT 5,
//! MARGIN_BOTTOM 24, left = (guiWidth-182)/2, top =
//! guiHeight-24-5. extractExperienceLevel: centred level
//! text at guiHeight-24-9-2, black (-16777216) outline
//! offsets +-1, green -8323296 (0xFF80FF20) centre, drawn
//! only when hasExperience && level > 0 (Hud gate).
//! Locator/jumpable-vehicle bars deferred.

pub const WIDTH: i32 = 182;
pub const HEIGHT: i32 = 5;
pub const MARGIN_BOTTOM: i32 = 24;
/// OG level-number colours (ARGB ints).
pub const LEVEL_OUTLINE_ARGB: i32 = -16777216;
pub const LEVEL_TEXT_ARGB: i32 = -8323296;

pub fn left(gui_width: i32) -> i32 {
    (gui_width - WIDTH) / 2
}
pub fn top(gui_height: i32) -> i32 {
    gui_height - MARGIN_BOTTOM - HEIGHT
}
/// (x, y) of the level number for a text of `text_width`:
/// x = (guiWidth - width)/2, y = guiHeight-24-9-2.
pub fn experience_level_pos(gui_width: i32, gui_height: i32, text_width: i32) -> (i32, i32) {
    (
        (gui_width - text_width) / 2,
        gui_height - MARGIN_BOTTOM - 9 - 2,
    )
}
