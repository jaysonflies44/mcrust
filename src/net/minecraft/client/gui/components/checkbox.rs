//! Port of `...components.Checkbox` (G2 subset) —
//! TESTED_PARTIAL. Sprites widget/checkbox,
//! widget/checkbox_highlighted, widget/checkbox_selected,
//! widget/checkbox_selected_highlighted (20x20). No G2
//! screen uses a checkbox yet (telemetry opt-in absent
//! as in OG when extra telemetry unavailable).

pub const SPRITE: &str = "widget/checkbox";
pub const SPRITE_HIGHLIGHTED: &str = "widget/checkbox_highlighted";
pub const SPRITE_SELECTED: &str = "widget/checkbox_selected";
pub const SPRITE_SELECTED_HIGHLIGHTED: &str = "widget/checkbox_selected_highlighted";
pub const BOX_SIZE: i32 = 20;
