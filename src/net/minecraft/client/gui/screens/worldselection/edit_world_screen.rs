//! Port of `...worldselection.EditWorldScreen` (G1 subset)
//! — TESTED_PARTIAL. Layout traced: vertical LinearLayout
//! spacing 5, width 200, centred: spacer 20, World Name
//! label (grey), name EditBox 200x20, Reset Icon,
//! Open World Folder, Make Backup, Open Backups Folder,
//! Optimize World (all 200x20), spacer 20, Save 98 +
//! Cancel 98 spacing 4. Title selectWorld.edit.title at
//! y 15 centred. Save active iff name non-blank
//! (StringUtil.isBlank responder). G1: rename (Save) is
//! real and persists; Reset Icon / folder / backup /
//! optimize are present-but-disabled (no icon file
//! management, file browser, backup or optimize systems;
//! Jayson rule). OG order note: the Save/Cancel row is
//! built early but added last, after the spacer.

use crate::net::minecraft::client::gui::components::button::Button;
use crate::net::minecraft::client::gui::components::edit_box;

pub const TITLE_KEY: &str = "selectWorld.edit.title";
pub const TITLE_Y: i32 = 15;
pub const NAME_LABEL_KEY: &str = "selectWorld.enterName";
pub const DEFAULT_WIDTH: i32 = 200;
pub const HALF_WIDTH: i32 = 98;
pub const SPACING: i32 = 5;

/// Content height: spacer20 + label9 + edit20 + 5 buttons
/// + spacer20 + row20, spacing 5 between 10 children.
pub fn content_height() -> i32 {
    20 + 9 + 20 + 5 * 20 + 20 + 20 + 9 * SPACING
}

/// (label y, buttons) centred in the screen.
pub fn buttons(width: i32, height: i32, name: &str, has_icon: bool) -> (i32, Vec<Button>) {
    let x = width / 2 - DEFAULT_WIDTH / 2;
    let top = (height - content_height()) / 2;
    let label_y = top + 20 + SPACING;
    let edit_y = label_y + 9 + SPACING;
    let mut y = edit_y + 20 + SPACING;
    let mut out = vec![edit_box::edit_box(
        "edit_world_name",
        x,
        edit_y,
        DEFAULT_WIDTH,
        name.to_string(),
        None,
    )];
    // Reset Icon: OG active iff icon file exists; G1 keeps
    // it present-but-disabled regardless (stated), so the
    // has_icon input only documents the OG condition.
    let _ = has_icon;
    for (id, key) in [
        ("reset_icon", "selectWorld.edit.resetIcon"),
        ("open_folder", "selectWorld.edit.openFolder"),
        ("make_backup", "selectWorld.edit.backup"),
        ("open_backups_folder", "selectWorld.edit.backupFolder"),
        ("optimize_world", "selectWorld.edit.optimize"),
    ] {
        out.push(Button::new(id, x, y, DEFAULT_WIDTH, 20, key).disabled());
        y += 20 + SPACING;
    }
    y += 20 + SPACING; // spacer
    let save = Button::new(
        "save_world_name",
        x,
        y,
        HALF_WIDTH,
        20,
        "selectWorld.edit.save",
    );
    out.push(if name.trim().is_empty() {
        save.disabled()
    } else {
        save
    });
    out.push(Button::new(
        "back",
        x + HALF_WIDTH + 4,
        y,
        HALF_WIDTH,
        20,
        "gui.cancel",
    ));
    (label_y, out)
}
