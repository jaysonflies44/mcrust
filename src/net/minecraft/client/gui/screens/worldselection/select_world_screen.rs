//! Port of `...worldselection.SelectWorldScreen` (C9+G1
//! subset) — TESTED_PARTIAL. Exact OG layout
//! (tools/evidence_g1.py): HeaderAndFooterLayout header
//! 8+9+8+20+4=49, footer 60. Header: title StringWidget
//! (selectWorld.title) + search EditBox 200x20 (hint
//! gui.selectWorld.search), vertical spacing 4, centred.
//! Footer GridLayout columnSpacing 8 rowSpacing 4, total
//! width 308 centred: Play Selected World (default 150,
//! span 2) + Create New World (150, span 2); Edit /
//! Delete / Re-Create / Back 71 each. Button enablement
//! from updateButtonStatus: none selected -> all four
//! disabled; selected -> primaryActionActive / canEdit /
//! canRecreate / canDelete, with Re-Create additionally
//! present-but-disabled in G1 (recreate flow unimplemented,
//! Jayson rule). List rows are WorldSelectionList entries
//! (not buttons); the menu layer hit-tests them.

use crate::net::minecraft::client::gui::components::button::Button;
use crate::net::minecraft::client::gui::components::edit_box;
use crate::net::minecraft::world::level::storage::level_summary::LevelSummary;

pub const TITLE_KEY: &str = "selectWorld.title";
pub const SEARCH_HINT_KEY: &str = "gui.selectWorld.search";
pub const HEADER_HEIGHT: i32 = 8 + 9 + 8 + 20 + 4;
pub const FOOTER_HEIGHT: i32 = 60;
pub const FOOTER_WIDTH: i32 = 308;

/// Title y: header content (9+4+20=33) centred in 49.
pub fn title_y() -> i32 {
    (HEADER_HEIGHT - 33) / 2
}
pub fn search_rect(width: i32) -> (i32, i32, i32, i32) {
    (width / 2 - 100, title_y() + 9 + 4, 200, 20)
}
/// Footer grid top: 44-high grid centred in 60.
pub fn footer_top(height: i32) -> i32 {
    height - FOOTER_HEIGHT + (FOOTER_HEIGHT - 44) / 2
}

/// Search field + footer buttons. `selected` drives
/// updateButtonStatus enablement.
pub fn buttons(
    width: i32,
    height: i32,
    search: &str,
    selected: Option<&LevelSummary>,
) -> Vec<Button> {
    let (sx, sy, sw, _) = search_rect(width);
    let x = width / 2 - FOOTER_WIDTH / 2;
    let y = footer_top(height);
    let y2 = y + 24;
    let play = Button::new("play_world", x, y, 150, 20, "selectWorld.select");
    let edit = Button::new("edit_world", x, y2, 71, 20, "selectWorld.edit");
    let delete = Button::new("delete_world", x + 79, y2, 71, 20, "selectWorld.delete");
    // Re-Create present-but-disabled in G1 even when OG
    // would enable it (recreate flow unimplemented).
    let recreate = Button::new(
        "recreate_world",
        x + 158,
        y2,
        71,
        20,
        "selectWorld.recreate",
    )
    .disabled();
    let (play, edit, delete) = match selected {
        None => (play.disabled(), edit.disabled(), delete.disabled()),
        Some(summary) => (
            if summary.primary_action_active() {
                play
            } else {
                play.disabled()
            },
            if summary.can_edit() {
                edit
            } else {
                edit.disabled()
            },
            if summary.can_delete() {
                delete
            } else {
                delete.disabled()
            },
        ),
    };
    vec![
        edit_box::edit_box(
            "search",
            sx,
            sy,
            sw,
            search.to_string(),
            Some(SEARCH_HINT_KEY),
        ),
        play,
        Button::new("create_world", x + 158, y, 150, 20, "selectWorld.create"),
        edit,
        delete,
        recreate,
        Button::new("back", x + 237, y2, 71, 20, "gui.back"),
    ]
}

/// Legacy list-area helper (C9): superseded by
/// world_selection_list::list_rect; kept for callers that
/// only need an approximate area.
pub fn list_area(width: i32, height: i32) -> (i32, i32, i32, i32) {
    super::world_selection_list::list_rect(width, height)
}
