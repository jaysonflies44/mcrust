//! Port of `...options.OptionsScreen` (G2, replaces the
//! C8 subset) — TESTED_PARTIAL. HeaderAndFooterLayout
//! header 61 / footer 33; header vertical spacing 8:
//! title options.title, sub-header FOV slider 150 +
//! Online button 150 spacing 8; grid 2 columns, cell
//! paddingHorizontal 4 / paddingBottom 4, buttons
//! 150x20 in OG order Skin/Sounds, Video/Controls,
//! Language/Chat, ResourcePacks/Accessibility,
//! Telemetry/Credits; footer Done 200. There is NO
//! Difficulty button here in 26.4.1 (it lives in
//! WorldOptionsScreen from Pause). Telemetry button
//! enabled so its screen opens; OG disables it when
//! !allowsTelemetry — stated difference, no telemetry
//! is collected. onClose returns to lastScreen;
//! removed() saves options.

use crate::net::minecraft::client::gui::components::button::Button;
use crate::net::minecraft::client::options::Options;

pub const TITLE_KEY: &str = "options.title";
pub const HEADER_HEIGHT: i32 = 61;
pub const FOOTER_HEIGHT: i32 = 33;
pub const COLUMNS: i32 = 2;

/// (button id, lang key) in OG grid order.
pub const GRID: &[(&str, &str)] = &[
    ("open_skin", "options.skinCustomisation"),
    ("open_sounds", "options.sounds"),
    ("open_video", "options.video"),
    ("open_controls", "options.controls"),
    ("open_language", "options.language"),
    ("open_chat", "options.chat"),
    ("open_packs", "options.resourcepack"),
    ("open_accessibility", "options.accessibility"),
    ("open_telemetry", "options.telemetry"),
    ("open_credits", "options.credits_and_attribution"),
];

pub fn title_y() -> i32 {
    // Header content 9+8+20=37 centred in 61.
    (HEADER_HEIGHT - 37) / 2
}

pub fn sub_header_y() -> i32 {
    title_y() + 9 + 8
}

pub fn grid_y(height: i32) -> i32 {
    let grid_h = 5 * (20 + 4);
    (HEADER_HEIGHT + 30).min(height - FOOTER_HEIGHT - grid_h)
}

pub fn buttons(width: i32, height: i32, options: &Options) -> Vec<Button> {
    let mut out = Vec::new();
    let left = width / 2 - 154;
    let right = width / 2 + 4;
    let (caption, label) = options.label("fov");
    out.push(
        Button::new("option", left, sub_header_y(), 150, 20, caption)
            .with_arg("fov")
            .with_opt_label(label)
            .slider(options.slider_fraction("fov")),
    );
    out.push(Button::new(
        "open_online",
        right,
        sub_header_y(),
        150,
        20,
        "options.online",
    ));
    let gy = grid_y(height);
    for (i, (id, key)) in GRID.iter().enumerate() {
        let x = if i % 2 == 0 { left } else { right };
        let y = gy + (i as i32 / 2) * 24;
        out.push(Button::new(id, x, y, 150, 20, key));
    }
    out.push(Button::new(
        "done",
        width / 2 - 100,
        height - FOOTER_HEIGHT + (FOOTER_HEIGHT - 20) / 2,
        200,
        20,
        "gui.done",
    ));
    out
}
