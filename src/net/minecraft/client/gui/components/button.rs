//! Traces `net/minecraft/client/gui/components/Button`.
//! TESTED_PARTIAL (C8+G1 subset; parity NOT_STARTED).
//! OG sprites widget/button, widget/button_highlighted,
//! widget/button_disabled (200x20; nine_slice border 3, the
//! disabled sprite border 1 — tools/evidence_g1.py).
//! DEFAULT_WIDTH 150 / DEFAULT_HEIGHT 20 traced G1 (C8 had
//! 200, the sprite width, not the builder default).
//! G1 adds the widget *kinds* the exact-OG title/select/
//! create screens need, carried on this struct because the
//! platform menu layer owns actions keyed by `id`: icon-only
//! buttons (SpriteIconButton/FriendsButton), menu tabs
//! (MenuTabBar.MenuTabButton), text fields (EditBox) and
//! cycle buttons (CycleButton NAME_AND_VALUE label
//! "name: value", CommonComponents.optionNameValue /
//! options.generic_value). Press handling, narration and
//! tooltips deferred; disabled = active false, greyed,
//! non-activating (contains() false).

use super::abstract_widget::AbstractWidget;
use crate::net::minecraft::client::options::OptLabel;

pub const SPRITE: &str = "widget/button";
pub const SPRITE_HIGHLIGHTED: &str = "widget/button_highlighted";
pub const SPRITE_DISABLED: &str = "widget/button_disabled";
/// button.png.mcmeta nine_slice border.
pub const NINE_SLICE_BORDER: i32 = 3;
/// button_disabled.png.mcmeta nine_slice border.
pub const DISABLED_NINE_SLICE_BORDER: i32 = 1;
pub const DEFAULT_WIDTH: i32 = 150;
pub const DEFAULT_HEIGHT: i32 = 20;

/// How the platform renderer draws this widget (G1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ButtonKind {
    /// Plain Button / CycleButton.
    Normal,
    /// SpriteIconButton ICON_ONLY: button sprite + centred
    /// icon sprite, no text.
    IconOnly,
    /// MenuTabBar.MenuTabButton (tab/tab_selected sprites).
    Tab { selected: bool },
    /// EditBox: text_field sprite, left-aligned value or
    /// grey hint when empty.
    TextField,
    /// AbstractSliderButton: slider sprite + 8-wide handle
    /// at fraction*(width-8) (G2).
    Slider { fraction: f64 },
    /// Checkbox: box sprite + label right of the box (G2).
    Checkbox { checked: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub widget: AbstractWidget,
    /// Platform action id (OG: OnPress callback).
    pub id: &'static str,
    /// Lang key resolved at runtime from OG en_us.json, or a
    /// literal own label when `label_is_key` is false.
    pub label: String,
    pub label_is_key: bool,
    /// CycleButton value lang key: label renders as
    /// "<name>: <value>" (options.generic_value "%s: %s").
    pub value_key: Option<&'static str>,
    pub kind: ButtonKind,
    /// Icon sprite id for IconOnly (e.g. "icon/language").
    pub icon: Option<&'static str>,
    /// Icon draw size in gui units (15 language/accessibility,
    /// 16 friends — CommonButtons/FriendsButton).
    pub icon_size: i32,
    /// EditBox hint lang key, shown grey when value empty.
    pub hint_key: Option<&'static str>,
    /// OptionInstance label (caption is `label` lang key).
    pub opt_label: Option<OptLabel>,
    /// Secondary action argument (option id, key name, …).
    pub action_arg: &'static str,
}

impl Button {
    pub fn new(id: &'static str, x: i32, y: i32, width: i32, height: i32, label_key: &str) -> Self {
        Self {
            widget: AbstractWidget::new(x, y, width, height),
            id,
            label: label_key.to_string(),
            label_is_key: true,
            value_key: None,
            kind: ButtonKind::Normal,
            icon: None,
            icon_size: 0,
            hint_key: None,
            opt_label: None,
            action_arg: "",
        }
    }
    pub fn literal(
        id: &'static str,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        label: String,
    ) -> Self {
        Self {
            widget: AbstractWidget::new(x, y, width, height),
            id,
            label,
            label_is_key: false,
            value_key: None,
            kind: ButtonKind::Normal,
            icon: None,
            icon_size: 0,
            hint_key: None,
            opt_label: None,
            action_arg: "",
        }
    }
    /// Present-but-disabled (Jayson G1 rule): visible, greyed
    /// via the disabled sprite, never activating.
    pub fn disabled(mut self) -> Self {
        self.widget.active = false;
        self
    }
    pub fn with_value_key(mut self, value_key: &'static str) -> Self {
        self.value_key = Some(value_key);
        self
    }
    pub fn with_opt_label(mut self, label: OptLabel) -> Self {
        self.opt_label = Some(label);
        self
    }
    pub fn with_arg(mut self, arg: &'static str) -> Self {
        self.action_arg = arg;
        self
    }
    pub fn slider(mut self, fraction: f64) -> Self {
        self.kind = ButtonKind::Slider {
            fraction: fraction.clamp(0.0, 1.0),
        };
        self
    }
    pub fn checkbox(mut self, checked: bool) -> Self {
        self.kind = ButtonKind::Checkbox { checked };
        self
    }
    pub fn is_slider(&self) -> bool {
        matches!(self.kind, ButtonKind::Slider { .. })
    }
    pub fn icon_only(
        id: &'static str,
        x: i32,
        y: i32,
        width: i32,
        label_key: &str,
        icon: &'static str,
        icon_size: i32,
    ) -> Self {
        let mut button = Self::new(id, x, y, width, DEFAULT_HEIGHT, label_key);
        button.kind = ButtonKind::IconOnly;
        button.icon = Some(icon);
        button.icon_size = icon_size;
        button
    }
    pub fn tab(
        id: &'static str,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        label_key: &str,
        selected: bool,
    ) -> Self {
        let mut button = Self::new(id, x, y, width, height, label_key);
        button.kind = ButtonKind::Tab { selected };
        button
    }
    pub fn text_field(
        id: &'static str,
        x: i32,
        y: i32,
        width: i32,
        value: String,
        hint_key: Option<&'static str>,
    ) -> Self {
        let mut button = Self::literal(id, x, y, width, DEFAULT_HEIGHT, value);
        button.kind = ButtonKind::TextField;
        button.hint_key = hint_key;
        button
    }
    /// AbstractButton sprite choice: disabled > highlighted
    /// (hovered/focused) > normal. Tabs/text fields use
    /// their own traced sprites.
    pub fn sprite(&self) -> &'static str {
        match self.kind {
            ButtonKind::Tab { selected: true } => {
                if self.widget.hovered {
                    "widget/tab_selected_highlighted"
                } else {
                    "widget/tab_selected"
                }
            }
            ButtonKind::Tab { selected: false } => {
                if self.widget.hovered {
                    "widget/tab_highlighted"
                } else {
                    "widget/tab"
                }
            }
            ButtonKind::TextField => {
                if self.widget.hovered {
                    "widget/text_field_highlighted"
                } else {
                    "widget/text_field"
                }
            }
            ButtonKind::Slider { .. } => {
                if self.widget.hovered && self.widget.active {
                    "widget/slider_highlighted"
                } else {
                    "widget/slider"
                }
            }
            // OG Checkbox WidgetSprites: highlighted
            // variants when hovered/focused.
            ButtonKind::Checkbox { checked } => match (checked, self.widget.hovered) {
                (true, true) => "widget/checkbox_selected_highlighted",
                (true, false) => "widget/checkbox_selected",
                (false, true) => "widget/checkbox_highlighted",
                (false, false) => "widget/checkbox",
            },
            ButtonKind::Normal | ButtonKind::IconOnly => {
                if !self.widget.active {
                    SPRITE_DISABLED
                } else if self.widget.hovered {
                    SPRITE_HIGHLIGHTED
                } else {
                    SPRITE
                }
            }
        }
    }
    pub fn contains(&self, x: f64, y: f64) -> bool {
        self.widget.active && self.widget.is_mouse_over(x, y)
    }
}
