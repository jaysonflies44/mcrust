//! Port of `net/minecraft/client/gui/components/tabs/MenuTabBar`
//! (G1 subset) — TESTED_PARTIAL. HEIGHT 24, MAX_WIDTH 400,
//! MARGIN 14; arrangeElements: tabsWidth =
//! min(400,width)-28, tabWidth = roundToward(tabsWidth/tabs,2),
//! layout x = roundToward((width-tabsWidth)/2,2), y 0.
//! MenuTabButton sprites widget/tab[_selected][_highlighted],
//! selected underline (width min(fontWidth, w-4), x centred,
//! y h-2, height 1, white active / -6250336 inactive),
//! label top offset 0 selected / 3 unselected
//! (SELECTED_OFFSET). TabManager/focus/narration deferred.

use crate::net::minecraft::client::gui::components::button::Button;

pub const HEIGHT: i32 = 24;
pub const MAX_WIDTH: i32 = 400;
pub const MARGIN: i32 = 14;
pub const SELECTED_OFFSET: i32 = 3;
pub const UNDERLINE_HEIGHT: i32 = 1;
pub const UNDERLINE_MARGIN_X: i32 = 4;
pub const UNDERLINE_MARGIN_BOTTOM: i32 = 2;
pub const UNDERLINE_INACTIVE: i32 = -6250336;

/// Mth.roundToward(value, 2) for the non-negative layout
/// values used here.
fn round_toward_2(value: i32) -> i32 {
    value - value.rem_euclid(2)
}

/// (first tab x, tab width) for `tab_count` tabs.
pub fn tab_geometry(screen_width: i32, tab_count: usize) -> (i32, i32) {
    let tabs_width = MAX_WIDTH.min(screen_width) - 2 * MARGIN;
    let tab_width = round_toward_2(tabs_width / tab_count.max(1) as i32);
    let x = round_toward_2((screen_width - tabs_width) / 2);
    (x, tab_width)
}

pub fn tab_button(
    id: &'static str,
    screen_width: i32,
    tab_count: usize,
    index: usize,
    label_key: &str,
    selected: bool,
) -> Button {
    let (x, tab_width) = tab_geometry(screen_width, tab_count);
    Button::tab(
        id,
        x + index as i32 * tab_width,
        0,
        tab_width,
        HEIGHT,
        label_key,
        selected,
    )
}
