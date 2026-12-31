//! Port of `...options.VideoSettingsScreen` (G2) —
//! TESTED_PARTIAL. Display/Quality/Preferences headers
//! and OG option order (displayOptions/qualityOptions/
//! preferenceOptions; Windows/macOS-only entries absent
//! on Android exactly as OG platform checks). Wired:
//! guiScale, gamma, renderDistance (capped, G7 consumes),
//! showAutosaveIndicator + attackIndicator stored. All
//! other video controls present-but-disabled (graphics
//! preset/clouds/particles/shadows/fullscreen/… systems
//! absent), including the exclusive-fullscreen-mode big
//! slider (no monitor modes on Android).

use crate::net::minecraft::client::gui::components::options_list::{small_rows, Entry, WidgetSpec};

pub const TITLE_KEY: &str = "options.videoTitle";
pub const DISPLAY_HEADER: &str = "options.video.display.header";
pub const QUALITY_HEADER: &str = "options.video.quality.header";
pub const PREFERENCES_HEADER: &str = "options.video.preferences.header";

pub fn entries() -> Vec<Entry> {
    let mut out = vec![
        Entry::Header(DISPLAY_HEADER),
        Entry::Big(WidgetSpec::DisabledSlider {
            label_key: "options.fullscreen.exclusive.mode",
            value_key: "options.fullscreen.unavailable",
        }),
    ];
    out.extend(small_rows(&[
        "framerateLimit",
        "enableVsync",
        "inactivityFpsLimit",
        "guiScale",
        "fullscreen",
        "exclusiveFullscreen",
        "gamma",
        "preferredGraphicsBackend",
    ]));
    out.push(Entry::Header(QUALITY_HEADER));
    out.push(Entry::Big(WidgetSpec::Option("graphicsPreset")));
    out.extend(small_rows(&[
        "biomeBlendRadius",
        "renderDistance",
        "prioritizeChunkUpdates",
        "simulationDistance",
        "ambientOcclusion",
        "cloudStatus",
        "particles",
        "mipmapLevels",
        "entityShadows",
        "entityDistanceScaling",
        "menuBackgroundBlurriness",
        "cloudRange",
        "cutoutLeaves",
        "weatherRadius",
        "textureFiltering",
        "maxAnisotropyBit",
        "improvedFog",
        "improvedTransparency",
    ]));
    out.push(Entry::Header(PREFERENCES_HEADER));
    out.extend(small_rows(&[
        "showAutosaveIndicator",
        "vignette",
        "attackIndicator",
        "chunkSectionFadeInTime",
    ]));
    out
}
