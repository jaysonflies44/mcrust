//! C8 GUI asset loading from the extracted verified client
//! JAR data (platform glue): en_us lang map, splashes, ascii
//! font sheet + chars grid, GUI sprite pixels. Nothing
//! proprietary is embedded; everything is read at runtime
//! from the official download. Missing files are errors,
//! never faked.

use std::collections::HashMap;
use std::path::Path;

use super::json::{self, Value};
use super::png::decode_png;
use crate::net::minecraft::client::gui::font::AsciiFont;

#[derive(Clone, Debug)]
pub struct GuiTexture {
    pub name: &'static str,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub struct GuiAssets {
    pub lang: HashMap<String, String>,
    pub splashes: Vec<String>,
    pub font: AsciiFont,
    pub font_rgba: Vec<u8>,
    pub font_width: u32,
    pub font_height: u32,
    pub textures: Vec<GuiTexture>,
    /// Panorama face pixels when the Activity downloaded the
    /// asset-index objects; None = menu_background fallback.
    /// CubeMap faces panorama_0..5 (all-or-none; None =
    /// dirt menu_background fallback, stated).
    pub panorama: Option<Vec<GuiTexture>>,
}

impl GuiAssets {
    pub fn text(&self, key: &str) -> String {
        self.lang
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_string())
    }
    /// Lang format with %s / %1$s substitution (OG
    /// Component.translatable with args, subset).
    pub fn text_format(&self, key: &str, args: &[&str]) -> String {
        let mut out = self.text(key);
        for (index, arg) in args.iter().enumerate() {
            out = out.replace(&format!("%{}$s", index + 1), arg);
        }
        for arg in args {
            out = out.replacen("%s", arg, 1);
        }
        out
    }
    pub fn texture(&self, name: &str) -> Option<&GuiTexture> {
        self.textures.iter().find(|t| t.name == name)
    }
}

const TEXTURES: [(&str, &str); 197] = [
    (
        "widget/button",
        "assets/minecraft/textures/gui/sprites/widget/button.png",
    ),
    (
        "widget/button_highlighted",
        "assets/minecraft/textures/gui/sprites/widget/button_highlighted.png",
    ),
    (
        "widget/button_disabled",
        "assets/minecraft/textures/gui/sprites/widget/button_disabled.png",
    ),
    (
        "hud/crosshair",
        "assets/minecraft/textures/gui/sprites/hud/crosshair.png",
    ),
    (
        "hud/hotbar",
        "assets/minecraft/textures/gui/sprites/hud/hotbar.png",
    ),
    (
        "hud/hotbar_selection",
        "assets/minecraft/textures/gui/sprites/hud/hotbar_selection.png",
    ),
    // H GUI: OG LogoRenderer title textures + FaviconTexture
    // missing icon + obsidian item face (runtime-extracted).
    (
        "title/minecraft",
        "assets/minecraft/textures/gui/title/minecraft.png",
    ),
    (
        "title/edition",
        "assets/minecraft/textures/gui/title/edition.png",
    ),
    (
        "misc/unknown_server",
        "assets/minecraft/textures/misc/unknown_server.png",
    ),
    ("block/obsidian", "assets/minecraft/textures/block/obsidian.png"),
    (
        "panorama_overlay",
        "assets/minecraft/textures/gui/title/background/panorama_overlay.png",
    ),
    (
        "menu_background",
        "assets/minecraft/textures/gui/menu_background.png",
    ),
    (
        "inworld_menu_background",
        "assets/minecraft/textures/gui/inworld_menu_background.png",
    ),
    // G1 exact-OG title/select/create sprites (runtime
    // extracted from the verified JAR, never embedded).
    (
        "widget/text_field",
        "assets/minecraft/textures/gui/sprites/widget/text_field.png",
    ),
    (
        "widget/text_field_highlighted",
        "assets/minecraft/textures/gui/sprites/widget/text_field_highlighted.png",
    ),
    (
        "widget/tab",
        "assets/minecraft/textures/gui/sprites/widget/tab.png",
    ),
    (
        "widget/tab_highlighted",
        "assets/minecraft/textures/gui/sprites/widget/tab_highlighted.png",
    ),
    (
        "widget/tab_selected",
        "assets/minecraft/textures/gui/sprites/widget/tab_selected.png",
    ),
    (
        "widget/tab_selected_highlighted",
        "assets/minecraft/textures/gui/sprites/widget/tab_selected_highlighted.png",
    ),
    (
        "widget/scroller",
        "assets/minecraft/textures/gui/sprites/widget/scroller.png",
    ),
    (
        "widget/scroller_background",
        "assets/minecraft/textures/gui/sprites/widget/scroller_background.png",
    ),
    (
        "icon/language",
        "assets/minecraft/textures/gui/sprites/icon/language.png",
    ),
    (
        "icon/accessibility",
        "assets/minecraft/textures/gui/sprites/icon/accessibility.png",
    ),
    (
        "friends/friends",
        "assets/minecraft/textures/gui/sprites/friends/friends.png",
    ),
    (
        "world_list/join",
        "assets/minecraft/textures/gui/sprites/world_list/join.png",
    ),
    (
        "world_list/join_highlighted",
        "assets/minecraft/textures/gui/sprites/world_list/join_highlighted.png",
    ),
    (
        "world_list/error",
        "assets/minecraft/textures/gui/sprites/world_list/error.png",
    ),
    (
        "world_list/error_highlighted",
        "assets/minecraft/textures/gui/sprites/world_list/error_highlighted.png",
    ),
    (
        "misc/unknown_pack",
        "assets/minecraft/textures/misc/unknown_pack.png",
    ),
    (
        "menu_list_background",
        "assets/minecraft/textures/gui/menu_list_background.png",
    ),
    (
        "header_separator",
        "assets/minecraft/textures/gui/header_separator.png",
    ),
    (
        "footer_separator",
        "assets/minecraft/textures/gui/footer_separator.png",
    ),
    (
        "tab_header_background",
        "assets/minecraft/textures/gui/tab_header_background.png",
    ),
    // G2 options-tree sprites.
    (
        "widget/slider",
        "assets/minecraft/textures/gui/sprites/widget/slider.png",
    ),
    (
        "widget/slider_highlighted",
        "assets/minecraft/textures/gui/sprites/widget/slider_highlighted.png",
    ),
    (
        "widget/slider_handle",
        "assets/minecraft/textures/gui/sprites/widget/slider_handle.png",
    ),
    (
        "widget/slider_handle_highlighted",
        "assets/minecraft/textures/gui/sprites/widget/slider_handle_highlighted.png",
    ),
    (
        "widget/checkbox",
        "assets/minecraft/textures/gui/sprites/widget/checkbox.png",
    ),
    (
        "widget/checkbox_highlighted",
        "assets/minecraft/textures/gui/sprites/widget/checkbox_highlighted.png",
    ),
    (
        "widget/checkbox_selected",
        "assets/minecraft/textures/gui/sprites/widget/checkbox_selected.png",
    ),
    (
        "widget/checkbox_selected_highlighted",
        "assets/minecraft/textures/gui/sprites/widget/checkbox_selected_highlighted.png",
    ),
    (
        "widget/locked_button",
        "assets/minecraft/textures/gui/sprites/widget/locked_button.png",
    ),
    (
        "widget/locked_button_highlighted",
        "assets/minecraft/textures/gui/sprites/widget/locked_button_highlighted.png",
    ),
    (
        "widget/locked_button_disabled",
        "assets/minecraft/textures/gui/sprites/widget/locked_button_disabled.png",
    ),
    (
        "widget/unlocked_button",
        "assets/minecraft/textures/gui/sprites/widget/unlocked_button.png",
    ),
    (
        "widget/unlocked_button_highlighted",
        "assets/minecraft/textures/gui/sprites/widget/unlocked_button_highlighted.png",
    ),
    (
        "widget/unlocked_button_disabled",
        "assets/minecraft/textures/gui/sprites/widget/unlocked_button_disabled.png",
    ),
    // G3 survival HUD sprites.
    (
        "hud/heart/container",
        "assets/minecraft/textures/gui/sprites/hud/heart/container.png",
    ),
    (
        "hud/heart/container_blinking",
        "assets/minecraft/textures/gui/sprites/hud/heart/container_blinking.png",
    ),
    (
        "hud/heart/container_hardcore",
        "assets/minecraft/textures/gui/sprites/hud/heart/container_hardcore.png",
    ),
    (
        "hud/heart/container_hardcore_blinking",
        "assets/minecraft/textures/gui/sprites/hud/heart/container_hardcore_blinking.png",
    ),
    (
        "hud/heart/full",
        "assets/minecraft/textures/gui/sprites/hud/heart/full.png",
    ),
    (
        "hud/heart/full_blinking",
        "assets/minecraft/textures/gui/sprites/hud/heart/full_blinking.png",
    ),
    (
        "hud/heart/half",
        "assets/minecraft/textures/gui/sprites/hud/heart/half.png",
    ),
    (
        "hud/heart/half_blinking",
        "assets/minecraft/textures/gui/sprites/hud/heart/half_blinking.png",
    ),
    (
        "hud/heart/hardcore_full",
        "assets/minecraft/textures/gui/sprites/hud/heart/hardcore_full.png",
    ),
    (
        "hud/heart/hardcore_full_blinking",
        "assets/minecraft/textures/gui/sprites/hud/heart/hardcore_full_blinking.png",
    ),
    (
        "hud/heart/hardcore_half",
        "assets/minecraft/textures/gui/sprites/hud/heart/hardcore_half.png",
    ),
    (
        "hud/heart/hardcore_half_blinking",
        "assets/minecraft/textures/gui/sprites/hud/heart/hardcore_half_blinking.png",
    ),
    (
        "hud/heart/absorbing_full",
        "assets/minecraft/textures/gui/sprites/hud/heart/absorbing_full.png",
    ),
    (
        "hud/heart/absorbing_half",
        "assets/minecraft/textures/gui/sprites/hud/heart/absorbing_half.png",
    ),
    (
        "hud/heart/absorbing_hardcore_full",
        "assets/minecraft/textures/gui/sprites/hud/heart/absorbing_hardcore_full.png",
    ),
    (
        "hud/heart/absorbing_hardcore_half",
        "assets/minecraft/textures/gui/sprites/hud/heart/absorbing_hardcore_half.png",
    ),
    (
        "hud/food_empty",
        "assets/minecraft/textures/gui/sprites/hud/food_empty.png",
    ),
    (
        "hud/food_half",
        "assets/minecraft/textures/gui/sprites/hud/food_half.png",
    ),
    (
        "hud/food_full",
        "assets/minecraft/textures/gui/sprites/hud/food_full.png",
    ),
    (
        "hud/food_empty_hunger",
        "assets/minecraft/textures/gui/sprites/hud/food_empty_hunger.png",
    ),
    (
        "hud/food_half_hunger",
        "assets/minecraft/textures/gui/sprites/hud/food_half_hunger.png",
    ),
    (
        "hud/food_full_hunger",
        "assets/minecraft/textures/gui/sprites/hud/food_full_hunger.png",
    ),
    (
        "hud/armor_empty",
        "assets/minecraft/textures/gui/sprites/hud/armor_empty.png",
    ),
    (
        "hud/armor_half",
        "assets/minecraft/textures/gui/sprites/hud/armor_half.png",
    ),
    (
        "hud/armor_full",
        "assets/minecraft/textures/gui/sprites/hud/armor_full.png",
    ),
    (
        "hud/air",
        "assets/minecraft/textures/gui/sprites/hud/air.png",
    ),
    (
        "hud/air_bursting",
        "assets/minecraft/textures/gui/sprites/hud/air_bursting.png",
    ),
    (
        "hud/air_empty",
        "assets/minecraft/textures/gui/sprites/hud/air_empty.png",
    ),
    (
        "hud/experience_bar_background",
        "assets/minecraft/textures/gui/sprites/hud/experience_bar_background.png",
    ),
    (
        "hud/experience_bar_progress",
        "assets/minecraft/textures/gui/sprites/hud/experience_bar_progress.png",
    ),
    // G4 survival inventory + pause icons + portrait.
    (
        "container/inventory",
        "assets/minecraft/textures/gui/container/inventory.png",
    ),
    // OG SlotWidget hover highlight sprites (24x24
    // nine-slice, border 4) + flat bucket item icons
    // (were missing: GUI batch silently skipped them).
    (
        "container/slot_highlight_back",
        "assets/minecraft/textures/gui/sprites/container/slot_highlight_back.png",
    ),
    (
        "container/slot_highlight_front",
        "assets/minecraft/textures/gui/sprites/container/slot_highlight_front.png",
    ),
    ("item/bucket", "assets/minecraft/textures/item/bucket.png"),
    (
        "item/water_bucket",
        "assets/minecraft/textures/item/water_bucket.png",
    ),
    (
        "item/lava_bucket",
        "assets/minecraft/textures/item/lava_bucket.png",
    ),
    (
        "container/slot/helmet",
        "assets/minecraft/textures/gui/sprites/container/slot/helmet.png",
    ),
    (
        "container/slot/chestplate",
        "assets/minecraft/textures/gui/sprites/container/slot/chestplate.png",
    ),
    (
        "container/slot/leggings",
        "assets/minecraft/textures/gui/sprites/container/slot/leggings.png",
    ),
    (
        "container/slot/boots",
        "assets/minecraft/textures/gui/sprites/container/slot/boots.png",
    ),
    (
        "container/slot/shield",
        "assets/minecraft/textures/gui/sprites/container/slot/shield.png",
    ),
    (
        "pause_menu/other_players",
        "assets/minecraft/textures/gui/sprites/pause_menu/other_players.png",
    ),
    (
        "pause_menu/feedback",
        "assets/minecraft/textures/gui/sprites/pause_menu/feedback.png",
    ),
    (
        "pause_menu/bug",
        "assets/minecraft/textures/gui/sprites/pause_menu/bug.png",
    ),
    (
        "recipe_book/button",
        "assets/minecraft/textures/gui/sprites/recipe_book/button.png",
    ),
    (
        "entity/player/wide/steve",
        "assets/minecraft/textures/entity/player/wide/steve.png",
    ),
    // G4 item icons: flat starter block textures
    // (same runtime-extracted files as the atlas).
    (
        "block/grass_block_side",
        "assets/minecraft/textures/block/grass_block_side.png",
    ),
    ("block/dirt", "assets/minecraft/textures/block/dirt.png"),
    (
        "block/grass_block_top",
        "assets/minecraft/textures/block/grass_block_top.png",
    ),
    (
        "block/grass_block_side_overlay",
        "assets/minecraft/textures/block/grass_block_side_overlay.png",
    ),
    (
        "block/oak_log_top",
        "assets/minecraft/textures/block/oak_log_top.png",
    ),
    ("block/stone", "assets/minecraft/textures/block/stone.png"),
    (
        "block/cobblestone",
        "assets/minecraft/textures/block/cobblestone.png",
    ),
    (
        "block/oak_planks",
        "assets/minecraft/textures/block/oak_planks.png",
    ),
    (
        "block/oak_log",
        "assets/minecraft/textures/block/oak_log.png",
    ),
    (
        "block/oak_leaves",
        "assets/minecraft/textures/block/oak_leaves.png",
    ),
    ("block/glass", "assets/minecraft/textures/block/glass.png"),
    ("block/sand", "assets/minecraft/textures/block/sand.png"),
    (
        "block/bedrock",
        "assets/minecraft/textures/block/bedrock.png",
    ),    // G5 creative inventory (runtime-extracted).
    (
        "container/creative_inventory/tab_items",
        "assets/minecraft/textures/gui/container/creative_inventory/tab_items.png",
    ),
    (
        "container/creative_inventory/tab_item_search",
        "assets/minecraft/textures/gui/container/creative_inventory/tab_item_search.png",
    ),
    (
        "container/creative_inventory/tab_inventory",
        "assets/minecraft/textures/gui/container/creative_inventory/tab_inventory.png",
    ),
    (
        "container/creative_inventory/scroller",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/scroller.png",
    ),
    (
        "container/creative_inventory/scroller_disabled",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/scroller_disabled.png",
    ),
    (
        "container/creative_inventory/tab_top_selected_1",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_1.png",
    ),
    (
        "container/creative_inventory/tab_top_selected_2",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_2.png",
    ),
    (
        "container/creative_inventory/tab_top_selected_3",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_3.png",
    ),
    (
        "container/creative_inventory/tab_top_selected_4",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_4.png",
    ),
    (
        "container/creative_inventory/tab_top_selected_5",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_5.png",
    ),
    (
        "container/creative_inventory/tab_top_selected_6",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_6.png",
    ),
    (
        "container/creative_inventory/tab_top_selected_7",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_7.png",
    ),
    (
        "container/creative_inventory/tab_top_unselected_1",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_1.png",
    ),
    (
        "container/creative_inventory/tab_top_unselected_2",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_2.png",
    ),
    (
        "container/creative_inventory/tab_top_unselected_3",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_3.png",
    ),
    (
        "container/creative_inventory/tab_top_unselected_4",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_4.png",
    ),
    (
        "container/creative_inventory/tab_top_unselected_5",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_5.png",
    ),
    (
        "container/creative_inventory/tab_top_unselected_6",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_6.png",
    ),
    (
        "container/creative_inventory/tab_top_unselected_7",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_7.png",
    ),
    (
        "container/creative_inventory/tab_bottom_selected_1",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_1.png",
    ),
    (
        "container/creative_inventory/tab_bottom_selected_2",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_2.png",
    ),
    (
        "container/creative_inventory/tab_bottom_selected_3",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_3.png",
    ),
    (
        "container/creative_inventory/tab_bottom_selected_4",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_4.png",
    ),
    (
        "container/creative_inventory/tab_bottom_selected_5",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_5.png",
    ),
    (
        "container/creative_inventory/tab_bottom_selected_6",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_6.png",
    ),
    (
        "container/creative_inventory/tab_bottom_selected_7",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_7.png",
    ),
    (
        "container/creative_inventory/tab_bottom_unselected_1",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_1.png",
    ),
    (
        "container/creative_inventory/tab_bottom_unselected_2",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_2.png",
    ),
    (
        "container/creative_inventory/tab_bottom_unselected_3",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_3.png",
    ),
    (
        "container/creative_inventory/tab_bottom_unselected_4",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_4.png",
    ),
    (
        "container/creative_inventory/tab_bottom_unselected_5",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_5.png",
    ),
    (
        "container/creative_inventory/tab_bottom_unselected_6",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_6.png",
    ),
    (
        "container/creative_inventory/tab_bottom_unselected_7",
        "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_7.png",
    ),
    (
        "block/bricks",
        "assets/minecraft/textures/block/bricks.png",
    ),
    (
        "block/cyan_wool",
        "assets/minecraft/textures/block/cyan_wool.png",
    ),
    (
        "item/oak_sign",
        "assets/minecraft/textures/item/oak_sign.png",
    ),
    (
        "item/redstone",
        "assets/minecraft/textures/item/redstone.png",
    ),
    (
        "block/bookshelf",
        "assets/minecraft/textures/block/bookshelf.png",
    ),
    (
        "item/compass_16",
        "assets/minecraft/textures/item/compass_16.png",
    ),
    (
        "item/diamond_pickaxe",
        "assets/minecraft/textures/item/diamond_pickaxe.png",
    ),
    (
        "item/netherite_sword",
        "assets/minecraft/textures/item/netherite_sword.png",
    ),
    (
        "item/golden_apple",
        "assets/minecraft/textures/item/golden_apple.png",
    ),
    (
        "item/iron_ingot",
        "assets/minecraft/textures/item/iron_ingot.png",
    ),
    (
        "item/creeper_spawn_egg",
        "assets/minecraft/textures/item/creeper_spawn_egg.png",
    ),
    (
        "block/command_block_front",
        "assets/minecraft/textures/block/command_block_front.png",
    ),
    (
        "item/paper",
        "assets/minecraft/textures/item/paper.png",
    ),
    (
        "entity/chest/normal",
        "assets/minecraft/textures/entity/chest/normal.png",
    ),    // Fix batch I GUI: creative/inventory/hotbar icon
    // faces for every tab item + tab icon, OG tooltip
    // background/frame, inworld list/separators
    // (runtime-extracted only; whitelist in client_data).
    (
        "block/coarse_dirt",
        "assets/minecraft/textures/block/coarse_dirt.png",
    ),
    (
        "block/red_sand",
        "assets/minecraft/textures/block/red_sand.png",
    ),
    (
        "block/red_sandstone",
        "assets/minecraft/textures/block/red_sandstone.png",
    ),
    (
        "block/red_sandstone_top",
        "assets/minecraft/textures/block/red_sandstone_top.png",
    ),
    (
        "block/ice",
        "assets/minecraft/textures/block/ice.png",
    ),
    (
        "block/packed_ice",
        "assets/minecraft/textures/block/packed_ice.png",
    ),
    (
        "block/blue_ice",
        "assets/minecraft/textures/block/blue_ice.png",
    ),
    (
        "block/snow",
        "assets/minecraft/textures/block/snow.png",
    ),
    (
        "block/terracotta",
        "assets/minecraft/textures/block/terracotta.png",
    ),
    (
        "block/white_terracotta",
        "assets/minecraft/textures/block/white_terracotta.png",
    ),
    (
        "block/orange_terracotta",
        "assets/minecraft/textures/block/orange_terracotta.png",
    ),
    (
        "block/magenta_terracotta",
        "assets/minecraft/textures/block/magenta_terracotta.png",
    ),
    (
        "block/light_blue_terracotta",
        "assets/minecraft/textures/block/light_blue_terracotta.png",
    ),
    (
        "block/yellow_terracotta",
        "assets/minecraft/textures/block/yellow_terracotta.png",
    ),
    (
        "block/lime_terracotta",
        "assets/minecraft/textures/block/lime_terracotta.png",
    ),
    (
        "block/pink_terracotta",
        "assets/minecraft/textures/block/pink_terracotta.png",
    ),
    (
        "block/gray_terracotta",
        "assets/minecraft/textures/block/gray_terracotta.png",
    ),
    (
        "block/light_gray_terracotta",
        "assets/minecraft/textures/block/light_gray_terracotta.png",
    ),
    (
        "block/cyan_terracotta",
        "assets/minecraft/textures/block/cyan_terracotta.png",
    ),
    (
        "block/purple_terracotta",
        "assets/minecraft/textures/block/purple_terracotta.png",
    ),
    (
        "block/blue_terracotta",
        "assets/minecraft/textures/block/blue_terracotta.png",
    ),
    (
        "block/brown_terracotta",
        "assets/minecraft/textures/block/brown_terracotta.png",
    ),
    (
        "block/green_terracotta",
        "assets/minecraft/textures/block/green_terracotta.png",
    ),
    (
        "block/red_terracotta",
        "assets/minecraft/textures/block/red_terracotta.png",
    ),
    (
        "block/black_terracotta",
        "assets/minecraft/textures/block/black_terracotta.png",
    ),
    (
        "block/spruce_log",
        "assets/minecraft/textures/block/spruce_log.png",
    ),
    (
        "block/spruce_log_top",
        "assets/minecraft/textures/block/spruce_log_top.png",
    ),
    (
        "block/poplar_log",
        "assets/minecraft/textures/block/poplar_log.png",
    ),
    (
        "block/poplar_log_top",
        "assets/minecraft/textures/block/poplar_log_top.png",
    ),
    (
        "block/spruce_leaves",
        "assets/minecraft/textures/block/spruce_leaves.png",
    ),
    (
        "block/red_poplar_leaves",
        "assets/minecraft/textures/block/red_poplar_leaves.png",
    ),
    (
        "block/orange_poplar_leaves",
        "assets/minecraft/textures/block/orange_poplar_leaves.png",
    ),
    (
        "block/yellow_poplar_leaves",
        "assets/minecraft/textures/block/yellow_poplar_leaves.png",
    ),
    (
        "block/poplar_sapling",
        "assets/minecraft/textures/block/poplar_sapling.png",
    ),
    (
        "block/short_grass",
        "assets/minecraft/textures/block/short_grass.png",
    ),
    (
        "block/red_shrub",
        "assets/minecraft/textures/block/red_shrub.png",
    ),
    (
        "block/brown_mushroom",
        "assets/minecraft/textures/block/brown_mushroom.png",
    ),
    (
        "block/command_block_side",
        "assets/minecraft/textures/block/command_block_side.png",
    ),
    (
        "item/leaf_litter",
        "assets/minecraft/textures/item/leaf_litter.png",
    ),
    (
        "tooltip/background",
        "assets/minecraft/textures/gui/sprites/tooltip/background.png",
    ),
    (
        "tooltip/frame",
        "assets/minecraft/textures/gui/sprites/tooltip/frame.png",
    ),
    (
        "inworld_menu_list_background",
        "assets/minecraft/textures/gui/inworld_menu_list_background.png",
    ),
    (
        "inworld_header_separator",
        "assets/minecraft/textures/gui/inworld_header_separator.png",
    ),
    (
        "inworld_footer_separator",
        "assets/minecraft/textures/gui/inworld_footer_separator.png",
    ),
];

fn load_texture(data_root: &Path, name: &'static str, rel: &str) -> Result<GuiTexture, String> {
    let bytes =
        std::fs::read(data_root.join(rel)).map_err(|e| format!("gui texture {rel}: {e}"))?;
    let img = decode_png(&bytes)?;
    Ok(GuiTexture {
        name,
        width: img.width,
        height: img.height,
        rgba: img.rgba,
    })
}

/// OG SplashRenderer scale: phase 1.8-|sin(ms%1000/1000*2pi)|*0.1,
/// scale = phase*100/(textWidth+32). Angle -PI/9 (-20 deg).
pub fn splash_scale(text_width: i32, millis: u64) -> f32 {
    let phase = 1.8
        - ((millis % 1000) as f32 / 1000.0 * std::f32::consts::TAU)
            .sin()
            .abs()
            * 0.1;
    phase * 100.0 / (text_width as f32 + 32.0)
}

/// User MC RUST logo fit inside OG logo box 256x44 at
/// (screenW/2-128, 30), aspect preserved, centred.
pub fn logo_fit(screen_w: f32, img_w: f32, img_h: f32) -> (f32, f32, f32, f32) {
    let scale = (256.0 / img_w).min(44.0 / img_h);
    let (w, h) = (img_w * scale, img_h * scale);
    (screen_w / 2.0 - w / 2.0, 30.0 + (44.0 - h) / 2.0, w, h)
}

/// CubeMap faces from a cache dir; all six square faces
/// required, else None (dirt fallback).
pub fn load_panorama_faces(dir: &Path) -> Option<Vec<GuiTexture>> {
    let mut faces = Vec::new();
    for i in 0..6 {
        let bytes = std::fs::read(dir.join(format!("panorama_{i}.png"))).ok()?;
        let img = decode_png(&bytes).ok()?;
        if img.width != img.height || img.width < 16 {
            return None;
        }
        faces.push(GuiTexture {
            name: match i {
                0 => "panorama_0",
                1 => "panorama_1",
                2 => "panorama_2",
                3 => "panorama_3",
                4 => "panorama_4",
                _ => "panorama_5",
            },
            width: img.width,
            height: img.height,
            rgba: img.rgba,
        });
    }
    Some(faces)
}

/// `panorama_path`: cache file written by the Activity from
/// the verified asset-index object, if the download worked.
pub fn load_gui_assets(
    data_root: &Path,
    panorama_path: Option<&Path>,
) -> Result<GuiAssets, String> {
    let lang_text = std::fs::read_to_string(data_root.join("assets/minecraft/lang/en_us.json"))
        .map_err(|e| format!("lang en_us: {e}"))?;
    let lang_value = json::parse(&lang_text).map_err(|e| e.to_string())?;
    let mut lang = HashMap::new();
    if let Value::Object(entries) = lang_value {
        for (k, v) in entries {
            if let Value::String(s) = v {
                lang.insert(k, s);
            }
        }
    }
    if lang.is_empty() {
        return Err("lang en_us parsed empty".into());
    }
    let splashes_text =
        std::fs::read_to_string(data_root.join("assets/minecraft/texts/splashes.txt"))
            .map_err(|e| format!("splashes: {e}"))?;
    let splashes: Vec<String> = splashes_text
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();

    // Font chars grid from OG font/include/default.json:
    // the ascii.png bitmap provider entry.
    let font_json =
        std::fs::read_to_string(data_root.join("assets/minecraft/font/include/default.json"))
            .map_err(|e| format!("font json: {e}"))?;
    let font_value = json::parse(&font_json).map_err(|e| e.to_string())?;
    let mut grid: Vec<Vec<u32>> = Vec::new();
    if let Some(providers) = font_value.get("providers").and_then(|v| v.as_array()) {
        for provider in providers {
            if provider.get("file").and_then(|v| v.as_str()) == Some("minecraft:font/ascii.png") {
                if let Some(chars) = provider.get("chars").and_then(|v| v.as_array()) {
                    for line in chars {
                        if let Some(s) = line.as_str() {
                            grid.push(s.chars().map(|c| c as u32).collect());
                        }
                    }
                }
            }
        }
    }
    if grid.is_empty() {
        return Err("ascii font provider not found in OG font json".into());
    }
    let font_bytes = std::fs::read(data_root.join("assets/minecraft/textures/font/ascii.png"))
        .map_err(|e| format!("ascii font png: {e}"))?;
    let font_img = decode_png(&font_bytes)?;
    let font = AsciiFont::from_sheet(
        &font_img.rgba,
        font_img.width as usize,
        font_img.height as usize,
        &grid,
    )?;

    let mut textures = Vec::new();
    for (name, rel) in TEXTURES {
        textures.push(load_texture(data_root, name, rel)?);
    }
    let panorama = panorama_path.and_then(|path| load_panorama_faces(path.parent()?));
    Ok(GuiAssets {
        lang,
        splashes,
        font,
        font_rgba: font_img.rgba,
        font_width: font_img.width,
        font_height: font_img.height,
        textures,
        panorama,
    })
}
