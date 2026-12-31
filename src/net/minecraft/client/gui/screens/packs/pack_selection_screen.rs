//! Port of `...packs.PackSelectionScreen` (G2) —
//! TESTED_PARTIAL. Header 49: title resourcePack.title,
//! drag-drop hint pack.dropInfo, search EditBox 200x15
//! (gui.packSelection.search); two 200-wide lists at
//! width/2-215 and width/2+15, y 49, height height-82,
//! headers pack.available.title / pack.selected.title; footer Open
//! Pack Folder (present-but-disabled: no pack folder
//! access) + Done, 150 spacing 8. Done active because
//! the built-in pack is selected (OG rule).

pub const TITLE_KEY: &str = "resourcePack.title";
pub const HEADER_HEIGHT: i32 = 49;
pub const LIST_WIDTH: i32 = 200;

pub fn list_positions(width: i32, height: i32) -> [(i32, i32, i32, i32); 2] {
    let y = HEADER_HEIGHT;
    let h = height - 82;
    [
        (width / 2 - 215, y, LIST_WIDTH, h),
        (width / 2 + 15, y, LIST_WIDTH, h),
    ]
}
