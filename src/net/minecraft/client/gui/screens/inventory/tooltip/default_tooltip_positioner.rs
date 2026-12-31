//! Port of `...inventory.tooltip.DefaultTooltipPositioner`
//! (26.4.1, decompiled individually, fix batch I) —
//! TESTED_PARTIAL. OG positionTooltip: result =
//! (mouseX, mouseY) + (12, -12); if result.x +
//! tooltipWidth > screenWidth, result.x =
//! max(result.x - 24 - tooltipWidth, 4); paddedHeight =
//! tooltipHeight + 3; if result.y + paddedHeight >
//! screenHeight, result.y = screenHeight - paddedHeight.
//! The tooltip follows the cursor/touch point; it is
//! never anchored to the hovered widget's origin (the
//! "Search Items" tab tooltip floating at the top-right
//! tab was that bug).

/// (x, y) of the tooltip text origin for cursor
/// (mouse_x, mouse_y) and text size (tooltip_width,
/// tooltip_height) on a screen_width x screen_height gui.
pub fn position_tooltip(
    screen_width: i32,
    screen_height: i32,
    mouse_x: i32,
    mouse_y: i32,
    tooltip_width: i32,
    tooltip_height: i32,
) -> (i32, i32) {
    let mut x = mouse_x + 12;
    let mut y = mouse_y - 12;
    if x + tooltip_width > screen_width {
        x = (x - 24 - tooltip_width).max(4);
    }
    let padded_height = tooltip_height + 3;
    if y + padded_height > screen_height {
        y = screen_height - padded_height;
    }
    (x, y)
}
