//! Port of `...options.AccessibilityOptionsScreen` (G2)
//! — TESTED_PARTIAL. First row: narrator cycle + Controls
//! link button (OG addSmall(first, narrator, controlsLink)
//! quirk: narrator widget is the first option), then the
//! remaining OG options. bobView wired/stored (G11
//! consumes); other toggles/sliders stored. Narrator,
//! highContrast (pack unavailable, OG disables it) and
//! rotateWithMinecart (feature absent) present-but-
//! disabled. Footer: accessibility link (present-but-
//! disabled, no external browser) + Done.

use crate::net::minecraft::client::gui::components::options_list::{small_rows, Entry, WidgetSpec};

pub const TITLE_KEY: &str = "options.accessibility.title";

pub fn entries() -> Vec<Entry> {
    let mut out = vec![Entry::Small(
        WidgetSpec::Option("narrator"),
        Some(WidgetSpec::button("open_controls", "options.controls")),
    )];
    out.extend(small_rows(&[
        "showSubtitles",
        "highContrast",
        "menuBackgroundBlurriness",
        "textBackgroundOpacity",
        "backgroundForChatOnly",
        "chatOpacity",
        "chatLineSpacing",
        "chatDelay",
        "notificationDisplayTime",
        "bobView",
        "screenEffectScale",
        "fovEffectScale",
        "darknessEffectScale",
        "damageTiltStrength",
        "glintSpeed",
        "glintStrength",
        "hideLightningFlash",
        "darkMojangStudiosBackground",
        "panoramaSpeed",
        "hideSplashTexts",
        "narratorHotkey",
        "rotateWithMinecart",
        "highContrastBlockOutline",
    ]));
    out
}
