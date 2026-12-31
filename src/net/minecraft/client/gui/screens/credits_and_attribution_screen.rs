//! Port of `...CreditsAndAttributionScreen` (G2) —
//! TESTED_PARTIAL. Header/footer 33, centred content
//! buttons 210 wide spacing 8: Credits, Attribution,
//! Licenses — all present-but-disabled (credits roll and
//! external links not ported; no invented text), Done
//! footer functional.

use crate::net::minecraft::client::gui::components::button::Button;

pub const TITLE_KEY: &str = "credits_and_attribution.screen.title";
pub const BUTTON_WIDTH: i32 = 210;

pub fn buttons(width: i32, height: i32) -> Vec<Button> {
    let labels = [
        "credits_and_attribution.button.credits",
        "credits_and_attribution.button.attribution",
        "credits_and_attribution.button.licenses",
    ];
    let content_h = height - 66;
    let total = 3 * 20 + 2 * 8;
    let mut y = 33 + (content_h - total) / 2;
    labels
        .iter()
        .map(|label| {
            let b = Button::new(
                "credits_link",
                width / 2 - BUTTON_WIDTH / 2,
                y,
                BUTTON_WIDTH,
                20,
                label,
            )
            .disabled();
            y += 28;
            b
        })
        .collect()
}
