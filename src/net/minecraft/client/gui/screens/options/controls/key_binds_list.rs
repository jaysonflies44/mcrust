//! Port of `...options.controls.KeyBindsList` (G2
//! subset) — TESTED_PARTIAL. Item height 20, row width
//! 340, category headers (underlined bold, centred),
//! entry: name left, change button 75x20, reset 50x20,
//! resetX = scrollBarX-50-10, changeX = resetX-5-75,
//! buttonY = contentY-2. Collision yellow stripe and
//! selected "> name <" states need a selection, which
//! needs rebind capture: present-but-disabled in G2 (no
//! hardware keyboard/mouse forwarding), so no selection
//! can occur; stored bindings shown verbatim.

use crate::net::minecraft::client::gui::components::button::Button;
use crate::net::minecraft::client::key_mapping::{
    key_display_name, sorted_key_mappings, Category, KeyMapping,
};
use crate::net::minecraft::client::options::Options;
use std::collections::BTreeMap;

pub const ITEM_HEIGHT: i32 = 20;
pub const ROW_WIDTH: i32 = 340;
pub const CHANGE_WIDTH: i32 = 75;
pub const RESET_WIDTH: i32 = 50;

pub enum Row {
    Category(Category),
    Key(&'static KeyMapping),
}

pub fn rows(translated: &dyn Fn(&str) -> String) -> Vec<Row> {
    let mut out = Vec::new();
    let mut last: Option<Category> = None;
    for m in sorted_key_mappings(translated) {
        if last != Some(m.category) {
            out.push(Row::Category(m.category));
            last = Some(m.category);
        }
        out.push(Row::Key(m));
    }
    out
}

pub fn content_height(row_count: usize) -> i32 {
    row_count as i32 * ITEM_HEIGHT + 4
}

pub struct KeyBindsLayout {
    pub buttons: Vec<Button>,
    /// (category label key, y)
    pub headers: Vec<(&'static str, i32)>,
    /// (key name lang key, x, y)
    pub names: Vec<(&'static str, i32, i32)>,
    pub content_height: i32,
    pub list_y: i32,
    pub list_height: i32,
}

pub fn layout(
    width: i32,
    height: i32,
    scroll: f64,
    options: &Options,
    translated: &dyn Fn(&str) -> String,
) -> KeyBindsLayout {
    let list_y = 33;
    let list_height = height - 66;
    let rows = rows(translated);
    let ch = content_height(rows.len());
    let scroll = scroll.clamp(0.0, (ch - list_height).max(0) as f64);
    let row_left = width / 2 - ROW_WIDTH / 2;
    let row_right = row_left + ROW_WIDTH;
    let scroll_bar_x = row_right + 8;
    let reset_x = scroll_bar_x - RESET_WIDTH - 10;
    let change_x = reset_x - 5 - CHANGE_WIDTH;
    let mut buttons = Vec::new();
    let mut headers = Vec::new();
    let mut names = Vec::new();
    let mut y = list_y + 2 - scroll as i32;
    for row in &rows {
        match row {
            Row::Category(c) => {
                // OG: text at contentBottom - lineHeight.
                headers.push((c.label_key(), y + ITEM_HEIGHT - 9));
            }
            Row::Key(m) => {
                names.push((m.name, row_left, y));
                let bound = options
                    .key_bindings
                    .get(m.name)
                    .map(|s| s.as_str())
                    .unwrap_or(m.default_key);
                let (label, _is_key) = key_display_name(bound);
                buttons.push(
                    Button::literal("key_change", change_x, y - 2, CHANGE_WIDTH, 20, label)
                        .with_arg(m.name)
                        .disabled(),
                );
                buttons.push(
                    Button::new(
                        "key_reset",
                        reset_x,
                        y - 2,
                        RESET_WIDTH,
                        20,
                        "controls.reset",
                    )
                    .with_arg(m.name)
                    .disabled(),
                );
            }
        }
        y += ITEM_HEIGHT;
    }
    KeyBindsLayout {
        buttons,
        headers,
        names,
        content_height: ch,
        list_y,
        list_height,
    }
}

/// Stored bindings that differ from OG defaults (reset
/// state evidence; reset itself present-but-disabled).
pub fn non_default_count(bindings: &BTreeMap<String, String>) -> usize {
    crate::net::minecraft::client::key_mapping::KEY_MAPPINGS
        .iter()
        .filter(|m| bindings.get(m.name).is_some_and(|v| v != m.default_key))
        .count()
}
