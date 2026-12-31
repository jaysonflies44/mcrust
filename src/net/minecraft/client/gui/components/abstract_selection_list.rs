//! Port of `net/minecraft/client/gui/components/AbstractSelectionList`
//! and AbstractScrollArea (G1 subset) — TESTED_PARTIAL.
//! Scroll geometry traced 2026-12-31 (tools/evidence_g1.py):
//! first entry at listY+2-scroll, contentHeight =
//! sum(entry heights)+4, maxScroll = max(0, content-height),
//! scroll clamped [0, max], rowLeft = x+width/2-rowWidth/2,
//! entry content padding 2, selection outline white focused
//! / -8355712 (0xFF808080) unfocused-or-hovered over black
//! fill -16777216, scrollbar width 6, min height 32,
//! scroller height clamp(h*h/content, 32, max(h-8,32)),
//! scrollBarX = rowRight+scrollbarWidth+2 (list override).
//! Focus/narration/keyboard navigation deferred; touch drag
//! scrolling is the platform adaptation (menu layer).

pub const SEPARATOR_HEIGHT: i32 = 2;
pub const CONTENT_PADDING: i32 = 2;
pub const SCROLLBAR_WIDTH: i32 = 6;
pub const SCROLLBAR_MIN_HEIGHT: i32 = 32;
pub const SCROLLER_SPRITE: &str = "widget/scroller";
pub const SCROLLER_BACKGROUND_SPRITE: &str = "widget/scroller_background";
/// Selection outline colours (ARGB ints in OG).
pub const SELECTION_OUTLINE_FOCUSED: i32 = -1;
pub const SELECTION_OUTLINE_UNFOCUSED: i32 = -8355712;
pub const SELECTION_FILL: i32 = -16777216;

pub fn content_height(entry_count: usize, entry_height: i32) -> i32 {
    entry_count as i32 * entry_height + 4
}
pub fn max_scroll_amount(entry_count: usize, entry_height: i32, list_height: i32) -> i32 {
    (content_height(entry_count, entry_height) - list_height).max(0)
}
pub fn clamp_scroll(scroll: f64, entry_count: usize, entry_height: i32, list_height: i32) -> f64 {
    scroll.clamp(
        0.0,
        max_scroll_amount(entry_count, entry_height, list_height) as f64,
    )
}
pub fn row_left(list_x: i32, list_width: i32, row_width: i32) -> i32 {
    list_x + list_width / 2 - row_width / 2
}
/// Y of entry `index`: getFirstEntryY - (int)scroll + index*h.
pub fn entry_y(list_y: i32, scroll: f64, index: usize, entry_height: i32) -> i32 {
    list_y + 2 - scroll as i32 + index as i32 * entry_height
}
pub fn scroll_bar_x(row_right: i32) -> i32 {
    row_right + SCROLLBAR_WIDTH + 2
}
pub fn scroller_height(list_height: i32, content_height: i32) -> i32 {
    if content_height <= 0 {
        return SCROLLBAR_MIN_HEIGHT;
    }
    ((list_height * list_height) / content_height)
        .clamp(SCROLLBAR_MIN_HEIGHT, (list_height - 8).max(32))
}
pub fn scroll_bar_y(list_y: i32, list_height: i32, scroll: f64, max_scroll: i32) -> i32 {
    if max_scroll == 0 {
        list_y
    } else {
        let content = list_height + max_scroll;
        (scroll as i32 * (list_height - scroller_height(list_height, content)) / max_scroll
            + list_y)
            .max(list_y)
    }
}
