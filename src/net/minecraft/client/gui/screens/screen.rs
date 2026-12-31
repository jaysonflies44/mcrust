//! Traces `net/minecraft/client/gui/screens/Screen`.
//! TESTED_PARTIAL (C8 subset; parity NOT_STARTED).
//! C8 subset port of `net.minecraft.client.gui.screens.Screen`:
//! pause/esc defaults and background identifiers/colours
//! (tools/evidence_c8.py). Widget tree, focus, narration and
//! render-state extraction deferred.

pub const MENU_BACKGROUND: &str = "textures/gui/menu_background.png";
pub const INWORLD_MENU_BACKGROUND: &str = "textures/gui/inworld_menu_background.png";
/// extractMenuBackgroundTexture tile size.
pub const MENU_BACKGROUND_TILE: i32 = 32;

/// OG extractMenuBackgroundTexture: blit(width, height,
/// texture 32x32) — UV span is size/32 in both axes, so the
/// 16x16 menu_background.png (black, alpha 64) tiles every
/// 32 gui units. The GL texture MUST use REPEAT wrap or the
/// clamped edge pixels stretch into stripes (H GUI fix:
/// block/dirt + separators were uploaded CLAMP_TO_EDGE).
pub fn tile_uv(width: f32, height: f32, tile: f32) -> (f32, f32) {
    (width / tile, height / tile)
}

/// Textures drawn with UV spans > 1 (tiled backgrounds and
/// separators); platform glue uploads these with REPEAT.
pub fn texture_tiles(name: &str) -> bool {
    matches!(
        name,
        "block/dirt"
            | "menu_background"
            | "inworld_menu_background"
            | "menu_list_background"
            | "inworld_menu_list_background"
            | "header_separator"
            | "footer_separator"
            | "inworld_header_separator"
            | "inworld_footer_separator"
            | "tab_header_background"
    )
}
/// extractTransparentBackground gradient (ARGB ints in OG).
pub const TRANSPARENT_GRADIENT_TOP: i32 = -1072689136;
pub const TRANSPARENT_GRADIENT_BOTTOM: i32 = -804253680;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    pub title_key: &'static str,
    pub width: i32,
    pub height: i32,
}

impl Screen {
    pub fn new(title_key: &'static str, width: i32, height: i32) -> Self {
        Self {
            title_key,
            width,
            height,
        }
    }
    /// OG default: every screen pauses singleplayer unless it
    /// overrides (TitleScreen overrides to false).
    pub fn is_pause_screen(&self) -> bool {
        true
    }
    pub fn should_close_on_esc(&self) -> bool {
        true
    }
    /// Background texture choice: in-world vs menu.
    pub fn menu_background(in_world: bool) -> &'static str {
        if in_world {
            INWORLD_MENU_BACKGROUND
        } else {
            MENU_BACKGROUND
        }
    }
}
