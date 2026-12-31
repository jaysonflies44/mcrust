//! Port of `...worldselection.WorldSelectionList` (G1
//! subset) — TESTED_PARTIAL. Traced 2026-12-31
//! (tools/evidence_g1.py): entry height 36, row width 270,
//! icon 32x32 at content origin (content padding 2), text
//! x = contentX+35, lines at contentY+1 / +12 / +21
//! (9+3 steps), grey -8355712 for lines 2-3, filter =
//! levelName or levelId lowercase-contains, selection
//! preserved by levelId across refilter, double-click or
//! icon click joins, hover icon overlay sprites
//! world_list/join[_highlighted] / error for corrupted.
//! Empty singleplayer list opens CreateWorldScreen fresh
//! (handleNewLevels) — there is no empty-state text in
//! singleplayer; NoWorldsEntry is upload-only. World icon
//! scope: icon.png (64x64, FaviconTexture) drawn 32x32 when
//! present, unknown_server fallback when absent/invalid,
//! plus join/error overlay on the selected/hovered row. Async loading, tooltips,
//! narration, symlink/locked/conversion states deferred.

use crate::net::minecraft::client::gui::components::abstract_selection_list;
use crate::net::minecraft::world::level::storage::level_summary::LevelSummary;

pub const ENTRY_HEIGHT: i32 = 36;
pub const ROW_WIDTH: i32 = 270;
pub const ICON_SIZE: i32 = 32;
pub const TEXT_GREY: i32 = -8355712;
pub const JOIN_SPRITE: &str = "world_list/join";
pub const JOIN_HIGHLIGHTED_SPRITE: &str = "world_list/join_highlighted";
pub const ERROR_SPRITE: &str = "world_list/error";
pub const ERROR_HIGHLIGHTED_SPRITE: &str = "world_list/error_highlighted";
/// OG FaviconTexture.MISSING_LOCATION (unknown_server,
/// not unknown_pack); icon.png itself is drawn when present.
pub const UNKNOWN_ICON: &str =
    crate::net::minecraft::client::gui::screens::favicon_texture::MISSING_TEXTURE;

/// OG filterAccepts: lowercase (Locale.ROOT) contains on
/// level name or level id. Filter is lowercased by caller
/// in OG (fillLevels); done here for both sides.
pub fn filter_accepts(filter: &str, level: &LevelSummary) -> bool {
    let filter = filter.to_lowercase();
    level.level_name.to_lowercase().contains(&filter)
        || level.level_id.to_lowercase().contains(&filter)
}

/// Indices into `levels` passing the filter, OG order.
pub fn filtered_indices(filter: &str, levels: &[LevelSummary]) -> Vec<usize> {
    levels
        .iter()
        .enumerate()
        .filter(|(_, level)| filter_accepts(filter, level))
        .map(|(index, _)| index)
        .collect()
}

/// List rect (x, y, w, h) inside SelectWorldScreen:
/// full width, header 49, footer 60.
pub fn list_rect(width: i32, height: i32) -> (i32, i32, i32, i32) {
    (
        0,
        super::select_world_screen::HEADER_HEIGHT,
        width,
        height
            - super::select_world_screen::HEADER_HEIGHT
            - super::select_world_screen::FOOTER_HEIGHT,
    )
}

pub fn row_left(width: i32) -> i32 {
    abstract_selection_list::row_left(0, width, ROW_WIDTH)
}

/// Entry rect for filtered position `position`.
pub fn entry_rect(width: i32, height: i32, scroll: f64, position: usize) -> (i32, i32, i32, i32) {
    let (_, list_y, _, _) = list_rect(width, height);
    (
        row_left(width),
        abstract_selection_list::entry_y(list_y, scroll, position, ENTRY_HEIGHT),
        ROW_WIDTH,
        ENTRY_HEIGHT,
    )
}

pub fn max_scroll(entry_count: usize, height: i32) -> i32 {
    let (_, _, _, list_height) = list_rect(0, height);
    abstract_selection_list::max_scroll_amount(entry_count, ENTRY_HEIGHT, list_height)
}

pub fn clamp_scroll(scroll: f64, entry_count: usize, height: i32) -> f64 {
    let (_, _, _, list_height) = list_rect(0, height);
    abstract_selection_list::clamp_scroll(scroll, entry_count, ENTRY_HEIGHT, list_height)
}

/// Filtered position at a point, if inside the list area
/// and on an entry row.
pub fn entry_at(
    width: i32,
    height: i32,
    scroll: f64,
    entry_count: usize,
    x: f64,
    y: f64,
) -> Option<usize> {
    let (_, list_y, _, list_height) = list_rect(width, height);
    if y < list_y as f64 || y >= (list_y + list_height) as f64 {
        return None;
    }
    let left = row_left(width);
    if x < left as f64 || x >= (left + ROW_WIDTH) as f64 {
        return None;
    }
    let rel = y - (list_y + 2) as f64 + scroll;
    if rel < 0.0 {
        return None;
    }
    let position = (rel / ENTRY_HEIGHT as f64) as usize;
    if position < entry_count {
        Some(position)
    } else {
        None
    }
}

/// OG mouseOverIcon: rel within the 32x32 icon at content
/// origin (entry + 2 padding).
pub fn mouse_over_icon(
    width: i32,
    height: i32,
    scroll: f64,
    position: usize,
    x: f64,
    y: f64,
) -> bool {
    let (entry_x, entry_y, _, _) = entry_rect(width, height, scroll, position);
    let rel_x = x - (entry_x + 2) as f64;
    let rel_y = y - (entry_y + 2) as f64;
    (0.0..ICON_SIZE as f64).contains(&rel_x) && (0.0..ICON_SIZE as f64).contains(&rel_y)
}
