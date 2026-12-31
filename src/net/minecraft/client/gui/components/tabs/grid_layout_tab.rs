//! Port of `net/minecraft/client/gui/components/tabs/GridLayoutTab`
//! (G1 subset) — TESTED_PARTIAL. doLayout aligns the tab's
//! grid in the tab area at (0.5, 0.16666667): x centred,
//! y = areaTop + (int)lerp(1/6, 0, areaHeight-gridHeight).
//! GridLayout engine deferred; create-screen tabs compute
//! traced row positions from these anchors.

pub const ALIGN_X: f32 = 0.5;
pub const ALIGN_Y: f32 = 0.16666667;

/// Top-left of a grid of grid_w x grid_h inside the tab area.
pub fn grid_origin(
    area_x: i32,
    area_y: i32,
    area_w: i32,
    area_h: i32,
    grid_w: i32,
    grid_h: i32,
) -> (i32, i32) {
    (
        area_x + (ALIGN_X * (area_w - grid_w) as f32) as i32,
        area_y + (ALIGN_Y * (area_h - grid_h) as f32) as i32,
    )
}
