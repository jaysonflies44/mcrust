//! Port of `net/minecraft/client/gui/Hud` — C8+G3,
//! TESTED_PARTIAL. Decompiled individually + bytecode/JAR
//! checked (tools/evidence_c8.py, tools/evidence_g3.py).
//!
//! C8 subset: crosshair 15x15 centred, hotbar 182x22 at
//! height-22, selection 24x23 at slot*20, slot items at
//! centre-90+i*20+2 / height-19, selected-item name at
//! height-59 (+14 when the player cannot be hurt),
//! tool-highlight timer 40 ticks, alpha fade timer*256/10.
//!
//! G3 adds extractPlayerHealth exact layout: xLeft =
//! width/2-91, xRight = width/2+91, yLineBase = height-39;
//! armor row above hearts (only when armor > 0), hearts
//! 9x9 every 8px left-to-right with container + full/half
//! (hardcore + blinking variants, low-health wobble from
//! the OG seeded random), food right-aligned at xRight
//! (empty + full/half, saturation-empty shake), air
//! bubbles above food (code path real; no water until G9
//! so air stays full and bubbles stay hidden), XP bar via
//! contextualbar::ExperienceBar, level number via
//! ContextualBar::extractExperienceLevel. Visibility is
//! OG: player health/food/air only when canHurtPlayer
//! (GameType.isSurvival), XP only when hasExperience
//! (isSurvival) — creative/spectator hide all three.
//! Attack indicator, boss bars, chat, titles, effects,
//! vehicle hearts, locator/jump bars deferred.

use super::hud__heart_type::HeartType;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::game_type::GameType;
use crate::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;

pub use super::hud__heart_type::HeartType as HudHeartType;
pub const CROSSHAIR_SPRITE: &str = "hud/crosshair";
pub const HOTBAR_SPRITE: &str = "hud/hotbar";
pub const HOTBAR_SELECTION_SPRITE: &str = "hud/hotbar_selection";
pub const ARMOR_EMPTY_SPRITE: &str = "hud/armor_empty";
pub const ARMOR_HALF_SPRITE: &str = "hud/armor_half";
pub const ARMOR_FULL_SPRITE: &str = "hud/armor_full";
pub const FOOD_EMPTY_SPRITE: &str = "hud/food_empty";
pub const FOOD_HALF_SPRITE: &str = "hud/food_half";
pub const FOOD_FULL_SPRITE: &str = "hud/food_full";
pub const FOOD_EMPTY_HUNGER_SPRITE: &str = "hud/food_empty_hunger";
pub const FOOD_HALF_HUNGER_SPRITE: &str = "hud/food_half_hunger";
pub const FOOD_FULL_HUNGER_SPRITE: &str = "hud/food_full_hunger";
pub const AIR_SPRITE: &str = "hud/air";
pub const AIR_POPPING_SPRITE: &str = "hud/air_bursting";
pub const AIR_EMPTY_SPRITE: &str = "hud/air_empty";
pub const TOOL_HIGHLIGHT_TICKS: i32 = 40;
pub const NUM_HEARTS_PER_ROW: i32 = 10;
pub const LINE_HEIGHT: i32 = 10;
pub const HEART_SIZE: i32 = 9;
pub const HEART_SEPARATION: i32 = 8;
pub const NUM_AIR_BUBBLES: i32 = 10;

/// OG MultiPlayerGameMode.canHurtPlayer / hasExperience:
/// localPlayerMode.isSurvival() (survival or adventure).
pub fn can_hurt_player(game_type: GameType) -> bool {
    game_type.is_survival()
}
pub fn has_experience(game_type: GameType) -> bool {
    game_type.is_survival()
}

pub fn crosshair_rect(gui_width: i32, gui_height: i32) -> (i32, i32, i32, i32) {
    ((gui_width - 15) / 2, (gui_height - 15) / 2, 15, 15)
}
pub fn hotbar_rect(gui_width: i32, gui_height: i32) -> (i32, i32, i32, i32) {
    (gui_width / 2 - 91, gui_height - 22, 182, 22)
}
pub fn selection_rect(gui_width: i32, gui_height: i32, slot: usize) -> (i32, i32, i32, i32) {
    (
        gui_width / 2 - 91 - 1 + slot as i32 * 20,
        gui_height - 22 - 1,
        24,
        23,
    )
}
pub fn slot_item_pos(gui_width: i32, gui_height: i32, slot: usize) -> (i32, i32) {
    (
        gui_width / 2 - 90 + slot as i32 * 20 + 2,
        gui_height - 16 - 3,
    )
}
/// OG GuiGraphicsExtractor.renderItemDecorations count text
/// position for a 16x16 slot icon at (x, y): text drawn OVER
/// the icon (after it, in painter order) at
/// x + 19 - 2 - textWidth, y + 6 + 3, white with shadow.
/// Bottom of the 8px glyph row is y+17, inside the 22px
/// hotbar (icon y = height-19, glyph bottom height-2).
pub fn count_text_pos(slot_x: i32, slot_y: i32, text_width: i32) -> (i32, i32) {
    (slot_x + 19 - 2 - text_width, slot_y + 6 + 3)
}
pub fn selected_name_y(gui_height: i32, can_hurt_player: bool) -> i32 {
    let mut y = gui_height - 59;
    if !can_hurt_player {
        y += 14;
    }
    y
}
/// Alpha 0..=255 for the selected-item name fade.
pub fn tool_highlight_alpha(timer: i32) -> i32 {
    ((timer as f32 * 256.0 / 10.0) as i32).clamp(0, 255)
}

/// One 9x9 HUD icon draw (sprite id, gui x, gui y).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconDraw {
    pub sprite: &'static str,
    pub x: i32,
    pub y: i32,
}

/// Player-health inputs for one HUD extract (OG reads them
/// from the camera player each frame).
#[derive(Clone, Copy, Debug)]
pub struct PlayerHealthState {
    pub health: f32,
    pub max_health: f32,
    pub absorption: f32,
    pub armor: i32,
    pub food_level: i32,
    pub saturation_level: f32,
    pub air_supply: i32,
    pub max_air_supply: i32,
    pub eye_in_water: bool,
    pub hardcore: bool,
    pub has_hunger_effect: bool,
}

/// Hud tick/extract state subset: tool highlight (C8) +
/// G3 health blink (lastHealth/displayHealth/healthBlink-
/// Time, OG tickPlayerHealth) + tickCount for wobble/shake.
#[derive(Clone, Debug)]
pub struct Hud {
    pub tool_highlight_timer: i32,
    pub last_selected_item: i32,
    pub tick_count: i32,
    pub last_health: i32,
    pub display_health: i32,
    pub last_health_time_ms: i64,
    pub health_blink_time: i64,
    /// H OG Hud.vignetteBrightness (init 1.0).
    pub vignette_brightness: f32,
}

/// H OG Hud.VIGNETTE_LOCATION texture (draw wiring in
/// the platform gui layer deferred: the texture is not
/// in GuiAssets yet and options.vignette is stored but
/// unread there; the math below is exact).
pub const VIGNETTE_TEXTURE: &str = "misc/vignette";

impl Default for Hud {
    fn default() -> Self {
        Self::new()
    }
}

impl Hud {
    pub fn new() -> Self {
        Self {
            tool_highlight_timer: 0,
            last_selected_item: -1,
            tick_count: 0,
            last_health: 0,
            display_health: 0,
            last_health_time_ms: 0,
            health_blink_time: 0,
            vignette_brightness: 1.0,
        }
    }

    /// H OG Hud.updateVignetteBrightness: target =
    /// clamp(1 - levelBrightness, 0, 1) where
    /// levelBrightness = Lightmap.getBrightness(
    /// dimensionType, maxLocalRawBrightness at camera
    /// eye block); vignetteBrightness lerps toward it
    /// by 0.01 per call (per frame extract). There is
    /// NO red hurt screen flash in OG 26.4.1: the
    /// vignette darkens with low light, and hurt red
    /// is the entity OverlayTexture row only (G11).
    pub fn update_vignette_brightness(&mut self, level_brightness: f32) {
        let brightness = (1.0 - level_brightness).clamp(0.0, 1.0);
        self.vignette_brightness =
            self.vignette_brightness + (brightness - self.vignette_brightness) * 0.01;
    }

    #[allow(clippy::doc_lazy_continuation)]
    /// H OG Hud.extractVignette colour: brightness =
    /// clamp(vignetteBrightness, 0, 1); world-border
    /// warning strength > 0 tints (red =
    /// brightness*(1-strength), greenBlue = brightness
    /// + (1-brightness)*strength), else grey
    /// (brightness, brightness, brightness). Alpha 1.
    /// The vignette texture (centre black, edges light
    /// grey) is blitted fullscreen with this colour
    /// when options.vignette is on, GuiPipeline.VIGNETTE
    /// blend (ZERO, ONE_MINUS_SRC_COLOR, bytecode):
    /// dst *= 1 - tex * colour, so dark areas
    /// (brightness -> 1) darken the edges most.
    pub fn vignette_color(&self, border_warning_strength: f32) -> [f32; 4] {
        let brightness = self.vignette_brightness.clamp(0.0, 1.0);
        if border_warning_strength > 0.0 {
            let strength = border_warning_strength.clamp(0.0, 1.0);
            let red = brightness * (1.0 - strength);
            let green_blue = brightness + (1.0 - brightness) * strength;
            [red, green_blue, green_blue, 1.0]
        } else {
            [brightness, brightness, brightness, 1.0]
        }
    }

    /// OG Hud.tick subset: tickCount++, tickPlayerHealth,
    /// tool-highlight countdown on selection change.
    /// `selected_item_id` -1 = empty hand (timer 0);
    /// `health` is the player health (ceil applied inside),
    /// `damage_cooldown_time` gates blink start exactly as
    /// OG, `now_ms` is Util.getMillis().
    pub fn tick(
        &mut self,
        selected_item_id: i32,
        health: f32,
        damage_cooldown_time: i32,
        now_ms: i64,
    ) {
        self.tick_count += 1;
        self.tick_player_health(health, damage_cooldown_time, now_ms);
        if selected_item_id < 0 {
            self.tool_highlight_timer = 0;
        } else if selected_item_id != self.last_selected_item {
            self.tool_highlight_timer = TOOL_HIGHLIGHT_TICKS;
        } else if self.tool_highlight_timer > 0 {
            self.tool_highlight_timer -= 1;
        }
        self.last_selected_item = selected_item_id;
    }

    fn tick_player_health(&mut self, health: f32, damage_cooldown_time: i32, now_ms: i64) {
        let current_health = health.ceil() as i32;
        if current_health < self.last_health && damage_cooldown_time > 0 {
            self.last_health_time_ms = now_ms;
            self.health_blink_time = self.tick_count as i64 + 20;
        } else if current_health > self.last_health && damage_cooldown_time > 0 {
            self.last_health_time_ms = now_ms;
            self.health_blink_time = self.tick_count as i64 + 10;
        }
        if now_ms - self.last_health_time_ms > 1000 {
            self.display_health = current_health;
            self.last_health_time_ms = now_ms;
        }
        self.last_health = current_health;
    }

    /// OG blink predicate in extractPlayerHealth.
    pub fn health_blink(&self) -> bool {
        self.health_blink_time > self.tick_count as i64
            && (self.health_blink_time - self.tick_count as i64) / 3 % 2 == 1
    }

    /// OG extractPlayerHealth icon list in draw order:
    /// armor, hearts (container, absorption, blink-old,
    /// current per container, right-to-left containers),
    /// food, air bubbles. Vehicle hearts absent (no
    /// vehicles), so food always shows and yLineAir drops
    /// the extra 10 exactly as OG vehicleHearts == 0.
    pub fn player_health_icons(
        &self,
        gui_width: i32,
        gui_height: i32,
        state: &PlayerHealthState,
    ) -> Vec<IconDraw> {
        let mut out = Vec::new();
        let current_health = state.health.ceil() as i32;
        let blink = self.health_blink();
        let old_health = self.display_health;
        let mut random = LegacyRandomSource::new(0);
        random.set_seed(self.tick_count as i64 * 312871);
        let x_left = gui_width / 2 - 91;
        let x_right = gui_width / 2 + 91;
        let y_line_base = gui_height - 39;
        let max_health = state
            .max_health
            .max(old_health as f32)
            .max(current_health as f32);
        let total_absorption = state.absorption.ceil() as i32;
        let num_health_rows = ((max_health + total_absorption as f32) / 2.0 / 10.0).ceil() as i32;
        let health_row_height = (10 - (num_health_rows - 2)).max(3);
        let mut y_line_air = y_line_base - 10;

        // extractArmor
        if state.armor > 0 {
            let y_line_armor = y_line_base - (num_health_rows - 1) * health_row_height - 10;
            for i in 0..10 {
                let xo = x_left + i * 8;
                let sprite = if i * 2 + 1 < state.armor {
                    ARMOR_FULL_SPRITE
                } else if i * 2 + 1 == state.armor {
                    ARMOR_HALF_SPRITE
                } else {
                    ARMOR_EMPTY_SPRITE
                };
                out.push(IconDraw {
                    sprite,
                    x: xo,
                    y: y_line_armor,
                });
            }
        }

        // extractHearts (HeartType.forPlayer = NORMAL in G3;
        // regeneration heartOffsetIndex needs the effect).
        let health_container_count = (max_health / 2.0).ceil() as i32;
        let absorption_container_count = (total_absorption as f32 / 2.0).ceil() as i32;
        let max_health_halves = health_container_count * 2;
        for container_index in (0..health_container_count + absorption_container_count).rev() {
            let row = container_index / 10;
            let column = container_index % 10;
            let xo = x_left + column * 8;
            let mut yo = y_line_base - row * health_row_height;
            if current_health + total_absorption <= 4 {
                yo += random.next_int_bound(2);
            }
            out.push(IconDraw {
                sprite: HeartType::Container.get_sprite(state.hardcore, false, blink),
                x: xo,
                y: yo,
            });
            let halves = container_index * 2;
            if container_index >= health_container_count {
                let absorption_halves = halves - max_health_halves;
                if absorption_halves < total_absorption {
                    let half = absorption_halves + 1 == total_absorption;
                    out.push(IconDraw {
                        sprite: HeartType::Absorbing.get_sprite(state.hardcore, half, false),
                        x: xo,
                        y: yo,
                    });
                }
            }
            if blink && halves < old_health {
                let half = halves + 1 == old_health;
                out.push(IconDraw {
                    sprite: HeartType::Normal.get_sprite(state.hardcore, half, true),
                    x: xo,
                    y: yo,
                });
            }
            if halves < current_health {
                let half = halves + 1 == current_health;
                out.push(IconDraw {
                    sprite: HeartType::Normal.get_sprite(state.hardcore, half, false),
                    x: xo,
                    y: yo,
                });
            }
        }

        // extractFood (vehicleHearts == 0 branch)
        self.extract_food_icons(&mut out, &mut random, state, y_line_base, x_right);
        y_line_air -= 10;

        // extractAirBubbles (vehicleHearts 0: rowOffset -1
        // would raise the line; OG getAirBubbleYLine with
        // 0 hearts: visibleRows=ceil(0/10)=0, offset -1,
        // y - (-1)*10 = y+10, cancelling the food drop).
        let y_line_air = y_line_air + 10;
        self.extract_air_icons(&mut out, &mut random, state, y_line_air, x_right);
        out
    }

    fn extract_food_icons(
        &self,
        out: &mut Vec<IconDraw>,
        random: &mut LegacyRandomSource,
        state: &PlayerHealthState,
        y_line_base: i32,
        x_right: i32,
    ) {
        let food = state.food_level;
        let (empty, half, full) = if state.has_hunger_effect {
            (
                FOOD_EMPTY_HUNGER_SPRITE,
                FOOD_HALF_HUNGER_SPRITE,
                FOOD_FULL_HUNGER_SPRITE,
            )
        } else {
            (FOOD_EMPTY_SPRITE, FOOD_HALF_SPRITE, FOOD_FULL_SPRITE)
        };
        for i in 0..10 {
            let mut yo = y_line_base;
            if state.saturation_level <= 0.0 && self.tick_count % (food * 3 + 1) == 0 {
                yo += random.next_int_bound(3) - 1;
            }
            let xo = x_right - i * 8 - 9;
            out.push(IconDraw {
                sprite: empty,
                x: xo,
                y: yo,
            });
            if i * 2 + 1 < food {
                out.push(IconDraw {
                    sprite: full,
                    x: xo,
                    y: yo,
                });
            }
            if i * 2 + 1 == food {
                out.push(IconDraw {
                    sprite: half,
                    x: xo,
                    y: yo,
                });
            }
        }
    }

    fn extract_air_icons(
        &self,
        out: &mut Vec<IconDraw>,
        random: &mut LegacyRandomSource,
        state: &PlayerHealthState,
        y_line_air: i32,
        x_right: i32,
    ) {
        let max_air = state.max_air_supply;
        let current_air = state.air_supply.clamp(0, max_air);
        if !(state.eye_in_water || current_air < max_air) {
            return;
        }
        let full_bubbles = current_air_supply_bubble(current_air, max_air, -2);
        let popping_position = current_air_supply_bubble(current_air, max_air, 0);
        let empty_delay = if current_air != 0 && state.eye_in_water {
            1
        } else {
            0
        };
        let empty_bubbles = 10 - current_air_supply_bubble(current_air, max_air, empty_delay);
        let is_popping = full_bubbles != popping_position;
        for bubble in 1..=10 {
            let x = x_right - (bubble - 1) * 8 - 9;
            if bubble <= full_bubbles {
                out.push(IconDraw {
                    sprite: AIR_SPRITE,
                    x,
                    y: y_line_air,
                });
            } else if is_popping && bubble == popping_position && state.eye_in_water {
                out.push(IconDraw {
                    sprite: AIR_POPPING_SPRITE,
                    x,
                    y: y_line_air,
                });
            } else if bubble > 10 - empty_bubbles {
                let wobble = if empty_bubbles == 10 && self.tick_count % 2 == 0 {
                    random.next_int_bound(2)
                } else {
                    0
                };
                out.push(IconDraw {
                    sprite: AIR_EMPTY_SPRITE,
                    x,
                    y: y_line_air + wobble,
                });
            }
        }
    }
}

/// OG getCurrentAirSupplyBubble: ceil((current+offset)*10/max).
pub fn current_air_supply_bubble(current: i32, max: i32, tick_offset: i32) -> i32 {
    (((current + tick_offset) * 10) as f32 / max as f32).ceil() as i32
}
