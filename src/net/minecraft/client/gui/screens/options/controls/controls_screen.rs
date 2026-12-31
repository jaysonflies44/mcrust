//! Port of `...options.controls.ControlsScreen` (G2) —
//! TESTED_PARTIAL. Mouse Settings + Key Binds buttons,
//! then OG toggles (ctrl-click entry only exists under
//! mac InputQuirks; absent on Android as in OG). A
//! clearly labelled platform section "Touch Controls
//! (McRust)" follows: look sensitivity + invert touch
//! axes, wired to the same OG options touch look reads.

use crate::net::minecraft::client::gui::components::options_list::{small_rows, Entry, WidgetSpec};

pub const TITLE_KEY: &str = "controls.title";
pub const TOUCH_HEADER: &str = "Touch Controls (McRust)";

pub fn entries() -> Vec<Entry> {
    let mut out = vec![Entry::Small(
        WidgetSpec::button("open_mouse", "options.mouse_settings"),
        Some(WidgetSpec::button("open_keybinds", "controls.keybinds")),
    )];
    out.extend(small_rows(&[
        "toggleCrouch",
        "toggleSprint",
        "toggleAttack",
        "toggleUse",
        "autoJump",
        "sprintWindow",
        "quitShortcuts",
        "operatorItemsTab",
    ]));
    out.push(Entry::HeaderLiteral(TOUCH_HEADER));
    out.push(Entry::Big(WidgetSpec::Option("sensitivity")));
    out.push(Entry::Small(
        WidgetSpec::Option("invertMouseX"),
        Some(WidgetSpec::Option("invertMouseY")),
    ));
    out
}
