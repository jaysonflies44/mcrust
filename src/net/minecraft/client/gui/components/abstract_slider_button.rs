//! Port of `...components.AbstractSliderButton` (G2
//! subset) — TESTED_PARTIAL. Sprites widget/slider,
//! widget/slider_highlighted, widget/slider_handle,
//! widget/slider_handle_highlighted (200x20 / 8x20,
//! nine_slice border 1 / 2,2,2,3 — evidence_g2.py).
//! HANDLE_WIDTH 8, handle x = x + (int)(value*(width-8)),
//! setValueFromMouse = (mouseX-(x+4))/(width-8) clamped
//! 0..=1, onClick sets dragging + value, onDrag updates,
//! onRelease ends drag. Keyboard canChangeValue path
//! deferred (no hardware keyboard forwarding).

pub const SLIDER_SPRITE: &str = "widget/slider";
pub const SLIDER_HIGHLIGHTED_SPRITE: &str = "widget/slider_highlighted";
pub const HANDLE_SPRITE: &str = "widget/slider_handle";
pub const HANDLE_HIGHLIGHTED_SPRITE: &str = "widget/slider_handle_highlighted";
pub const HANDLE_WIDTH: i32 = 8;
pub const HANDLE_HALF_WIDTH: i32 = 4;
pub const DEFAULT_HEIGHT: i32 = 20;
pub const TEXT_MARGIN: i32 = 2;

pub fn handle_x(x: i32, width: i32, value: f64) -> i32 {
    x + (value.clamp(0.0, 1.0) * (width - HANDLE_WIDTH) as f64) as i32
}

/// OG setValueFromMouse + setValue clamp.
pub fn value_from_mouse(mouse_x: f64, x: i32, width: i32) -> f64 {
    ((mouse_x - (x + HANDLE_HALF_WIDTH) as f64) / (width - HANDLE_WIDTH) as f64).clamp(0.0, 1.0)
}
