//! Port of `net/minecraft/client/OptionInstance` (G2
//! subset) — TESTED_PARTIAL. Value-set kinds, slider
//! mapping formulas (IntRangeBase.toSliderValue /
//! fromSliderValue, UnitDouble, SliderableEnum) and
//! button-factory choice (slider vs text cycle) are
//! implemented in `super::options` (descriptor table) and
//! `gui::components::abstract_slider_button`; this module
//! records the traced constants. Delayed slider apply
//! (600 ms for non-immediate IntRanges: renderDistance,
//! simulationDistance, biomeBlendRadius) is not modelled:
//! G2 applies on drag and saves on release (stated).

pub const SLIDER_DELAYED_APPLY_MS: u64 = 600;
/// CycleButton default width from createButton(options).
pub const DEFAULT_BUTTON_WIDTH: i32 = 150;
