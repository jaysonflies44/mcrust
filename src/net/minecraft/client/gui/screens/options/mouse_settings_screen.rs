//! Port of `...options.MouseSettingsScreen` (G2) —
//! TESTED_PARTIAL. Sensitivity slider wired to touch
//! look; invert X/Y wired to touch look sign; wheel/
//! discrete/cursor stored (no mouse).

use crate::net::minecraft::client::gui::components::options_list::{small_rows, Entry};

pub const TITLE_KEY: &str = "options.mouse_settings.title";

pub fn entries() -> Vec<Entry> {
    small_rows(&[
        "sensitivity",
        "mouseWheelSensitivity",
        "discreteMouseScroll",
        "invertMouseX",
        "invertMouseY",
        "allowCursorChanges",
    ])
}
