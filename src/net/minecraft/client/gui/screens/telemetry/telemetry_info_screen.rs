//! Port of `...telemetry.TelemetryInfoScreen` (G2) —
//! TESTED_PARTIAL. Header: title telemetry_info.screen.title,
//! description telemetry_info.screen.description, Privacy
//! Statement + Give Feedback buttons 150 spacing 8
//! (present-but-disabled: external links). Content:
//! event list area (empty — no telemetry is collected).
//! Footer: View Data (present-but-disabled) + Done.
//! Opt-in checkbox absent exactly as OG when extra
//! telemetry is unavailable; optInTelemetry stored
//! disabled in options.

use crate::net::minecraft::client::gui::components::button::Button;

pub const TITLE_KEY: &str = "telemetry_info.screen.title";
pub const DESCRIPTION_KEY: &str = "telemetry_info.screen.description";

pub fn header_buttons(width: i32) -> Vec<Button> {
    let total = 2 * 150 + 8;
    let x = width / 2 - total / 2;
    vec![
        Button::new(
            "telemetry_privacy",
            x,
            61,
            150,
            20,
            "telemetry_info.button.privacy_statement",
        )
        .disabled(),
        Button::new(
            "telemetry_feedback",
            x + 158,
            61,
            150,
            20,
            "telemetry_info.button.give_feedback",
        )
        .disabled(),
    ]
}
