//! Port of `...inventory.tooltip.TooltipRenderUtil`
//! (26.4.1, decompiled individually, fix batch I) —
//! TESTED_PARTIAL. extractTooltipBackground: background
//! sprite tooltip/background + frame sprite
//! tooltip/frame, both nine-sliced (100x100, border 9 /
//! border 10 stretch_inner per .mcmeta) at
//! (x - PADDING_LEFT - MARGIN, y - PADDING_TOP - MARGIN)
//! sized (w + 3 + 3 + 18, h + 3 + 3 + 18).

pub const BACKGROUND_SPRITE: &str = "tooltip/background";
pub const FRAME_SPRITE: &str = "tooltip/frame";
pub const MOUSE_OFFSET: i32 = 12;
pub const PADDING_LEFT: i32 = 3;
pub const PADDING_RIGHT: i32 = 3;
pub const PADDING_TOP: i32 = 3;
pub const PADDING_BOTTOM: i32 = 3;
pub const MARGIN: i32 = 9;
/// Nine-slice sprite size / borders (.mcmeta).
pub const SPRITE_SIZE: i32 = 100;
pub const BACKGROUND_BORDER: i32 = 9;
pub const FRAME_BORDER: i32 = 10;

/// (x0, y0, padded_width, padded_height) of the tooltip
/// background for text at (x, y) sized (w, h).
pub fn background_rect(x: i32, y: i32, w: i32, h: i32) -> (i32, i32, i32, i32) {
    (
        x - PADDING_LEFT - MARGIN,
        y - PADDING_TOP - MARGIN,
        w + PADDING_LEFT + PADDING_RIGHT + 2 * MARGIN,
        h + PADDING_TOP + PADDING_BOTTOM + 2 * MARGIN,
    )
}
