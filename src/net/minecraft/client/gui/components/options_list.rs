//! Port of `...components.OptionsList` (G2 subset) —
//! TESTED_PARTIAL. BIG_BUTTON_WIDTH 310,
//! DEFAULT_ITEM_HEIGHT 25, row width 310, small widgets
//! 150 wide at screenWidth/2-155 and +160, header entry
//! height paddingTop(0 first, 18 after)+18, list under a
//! HeaderAndFooterLayout (header 33, footer 33 default).
//! Scroll geometry reuses AbstractSelectionList (first
//! entry listY+2-scroll, contentHeight sum+4). Touch drag
//! scrolling is the platform adaptation (menu layer);
//! applyUnsavedChanges/resetOption are folded into the
//! menu slider handling (apply on drag, save on release).

use super::button::Button;
use crate::net::minecraft::client::options::{
    option_def, OptLabel, Options, MODEL_PARTS, SOUND_SOURCES,
};

pub const BIG_BUTTON_WIDTH: i32 = 310;
pub const DEFAULT_ITEM_HEIGHT: i32 = 25;
pub const SMALL_BUTTON_WIDTH: i32 = 150;
pub const SMALL_X_OFFSET: i32 = 160;
pub const ROW_WIDTH: i32 = 310;

#[derive(Clone, Copy, Debug)]
pub enum WidgetSpec {
    /// OptionInstance widget by option id.
    Option(&'static str),
    /// SoundSource volume slider by SOUND_SOURCES index.
    Sound(usize),
    /// PlayerModelPart on/off cycle by MODEL_PARTS index.
    ModelPart(usize),
    /// Plain/cycle screen button.
    Button {
        id: &'static str,
        label_key: &'static str,
        arg: &'static str,
        disabled: bool,
    },
    /// Disabled on/off cycle with fixed value.
    DisabledCycle {
        label_key: &'static str,
        value_key: &'static str,
    },
    /// Disabled slider with a fixed label (fullscreen mode).
    DisabledSlider {
        label_key: &'static str,
        value_key: &'static str,
    },
}

impl WidgetSpec {
    pub fn button(id: &'static str, label_key: &'static str) -> Self {
        WidgetSpec::Button {
            id,
            label_key,
            arg: "",
            disabled: false,
        }
    }
    pub fn disabled_button(id: &'static str, label_key: &'static str) -> Self {
        WidgetSpec::Button {
            id,
            label_key,
            arg: "",
            disabled: true,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Entry {
    Header(&'static str),
    /// Platform-addition header (literal text, labelled).
    HeaderLiteral(&'static str),
    Big(WidgetSpec),
    Small(WidgetSpec, Option<WidgetSpec>),
}

impl Entry {
    pub fn height(&self, first: bool) -> i32 {
        match self {
            Entry::Header(_) | Entry::HeaderLiteral(_) => {
                let padding_top = if first { 0 } else { 18 };
                padding_top + 18
            }
            _ => DEFAULT_ITEM_HEIGHT,
        }
    }
}

/// Pair a flat OG option list into small rows (addSmall).
pub fn small_rows(ids: &[&'static str]) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < ids.len() {
        let second = ids.get(i + 1).map(|id| WidgetSpec::Option(id));
        out.push(Entry::Small(WidgetSpec::Option(ids[i]), second));
        i += 2;
    }
    out
}

pub struct ListLayout {
    pub buttons: Vec<Button>,
    /// (lang key or literal, y, is_literal)
    pub headers: Vec<(&'static str, i32, bool)>,
    pub content_height: i32,
    pub list_y: i32,
    pub list_height: i32,
}

pub fn content_height(entries: &[Entry]) -> i32 {
    let mut total = 4;
    for (i, e) in entries.iter().enumerate() {
        total += e.height(i == 0);
    }
    total
}

pub fn max_scroll(entries: &[Entry], list_height: i32) -> i32 {
    (content_height(entries) - list_height).max(0)
}

pub fn clamp_scroll(entries: &[Entry], scroll: f64, list_height: i32) -> f64 {
    scroll.clamp(0.0, max_scroll(entries, list_height) as f64)
}

/// Lay out entries in a HeaderAndFooterLayout content
/// area (header_height..height-footer_height).
pub fn layout(
    entries: &[Entry],
    width: i32,
    height: i32,
    header_height: i32,
    footer_height: i32,
    scroll: f64,
    options: &Options,
) -> ListLayout {
    let list_y = header_height;
    let list_height = height - header_height - footer_height;
    let scroll = clamp_scroll(entries, scroll, list_height);
    let mut buttons = Vec::new();
    let mut headers = Vec::new();
    let mut y = list_y + 2 - scroll as i32;
    for (i, entry) in entries.iter().enumerate() {
        let h = entry.height(i == 0);
        match entry {
            Entry::Header(key) => {
                let padding_top = if i == 0 { 0 } else { 18 };
                headers.push((*key, y + padding_top, false));
            }
            Entry::HeaderLiteral(text) => {
                let padding_top = if i == 0 { 0 } else { 18 };
                headers.push((*text, y + padding_top, true));
            }
            Entry::Big(spec) => {
                buttons.push(widget_button(
                    *spec,
                    width / 2 - 155,
                    y,
                    BIG_BUTTON_WIDTH,
                    options,
                ));
            }
            Entry::Small(first, second) => {
                buttons.push(widget_button(
                    *first,
                    width / 2 - 155,
                    y,
                    SMALL_BUTTON_WIDTH,
                    options,
                ));
                if let Some(spec) = second {
                    buttons.push(widget_button(
                        *spec,
                        width / 2 - 155 + SMALL_X_OFFSET,
                        y,
                        SMALL_BUTTON_WIDTH,
                        options,
                    ));
                }
            }
        }
        y += h;
    }
    ListLayout {
        buttons,
        headers,
        content_height: content_height(entries),
        list_y,
        list_height,
    }
}

fn widget_button(spec: WidgetSpec, x: i32, y: i32, width: i32, options: &Options) -> Button {
    match spec {
        WidgetSpec::Option(id) => {
            let (caption, label) = options.label(id);
            let mut b = Button::new("option", x, y, width, 20, caption)
                .with_arg(id)
                .with_opt_label(label);
            if let Some(d) = option_def(id) {
                if d.kind.is_slider() {
                    b = b.slider(options.slider_fraction(id));
                }
                if !d.enabled {
                    b = b.disabled();
                }
            }
            b
        }
        WidgetSpec::Sound(index) => {
            let (caption, label) = options.sound_label(index);
            Button::new("sound_volume", x, y, width, 20, caption)
                .with_arg(SOUND_SOURCES[index].0)
                .with_opt_label(label)
                .slider(options.sound_volume(index))
        }
        WidgetSpec::ModelPart(index) => {
            let (part, caption) = MODEL_PARTS[index];
            let on = options.model_parts[index];
            Button::new("model_part", x, y, width, 20, caption)
                .with_arg(part)
                .with_opt_label(OptLabel::GenericKey(if on {
                    "options.on"
                } else {
                    "options.off"
                }))
        }
        WidgetSpec::Button {
            id,
            label_key,
            arg,
            disabled,
        } => {
            let b = Button::new(id, x, y, width, 20, label_key).with_arg(arg);
            if disabled {
                b.disabled()
            } else {
                b
            }
        }
        WidgetSpec::DisabledCycle {
            label_key,
            value_key,
        } => Button::new("disabled_cycle", x, y, width, 20, label_key)
            .with_opt_label(OptLabel::GenericKey(value_key))
            .disabled(),
        WidgetSpec::DisabledSlider {
            label_key,
            value_key,
        } => Button::new("disabled_slider", x, y, width, 20, label_key)
            .with_opt_label(OptLabel::GenericKey(value_key))
            .slider(0.0)
            .disabled(),
    }
}
