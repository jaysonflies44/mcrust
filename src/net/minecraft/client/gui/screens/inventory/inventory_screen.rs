//! Port of `net/minecraft/client/gui/screens/inventory/InventoryScreen` — G4, TESTED_PARTIAL.
//! Decompiled individually + bytecode-checked
//! 2026-12-31 (tools/evidence_g4.py).
//!
//! OG facts: title container.crafting at
//! titleLabelX 97, titleLabelY 6 (extractLabels draws
//! only the crafting title; no inventory label),
//! background blit inventory.png 176x166 from the
//! 256x256 sheet at leftPos/topPos, player portrait
//! rect (left+26, top+8)-(left+75, top+78) scale 30
//! (EntityPortraitWidget follows-mouse; G4 draws a
//! flat front projection from the OG steve skin
//! texture, stated substitute — full player model is
//! G7), recipe-book button at (left+104,
//! height/2-22) present-but-disabled (recipe book
//! system absent, Jayson G1 rule), effects sidebar
//! absent (no mob effects). Creative switch in
//! containerTick is G5.

use super::abstract_container_screen::ContainerLayout;

pub const TITLE_KEY: &str = "container.crafting";
pub const TITLE_LABEL_X: i32 = 97;
pub const TITLE_LABEL_Y: i32 = 6;
/// Portrait rect offsets from leftPos/topPos.
pub const PORTRAIT_X0: i32 = 26;
pub const PORTRAIT_Y0: i32 = 8;
pub const PORTRAIT_X1: i32 = 75;
pub const PORTRAIT_Y1: i32 = 78;
pub const PORTRAIT_SCALE: f32 = 30.0;
/// Recipe-book button: leftPos+104, height/2-22, 20x18
/// sprite recipe_book/button (present-but-disabled).
pub const RECIPE_BUTTON_DX: i32 = 104;
pub const RECIPE_BUTTON_DY: i32 = -22;
pub const RECIPE_BUTTON_SPRITE: &str = "recipe_book/button";
pub const RECIPE_BUTTON_WIDTH: i32 = 20;
pub const RECIPE_BUTTON_HEIGHT: i32 = 18;

pub fn layout(gui_width: i32, gui_height: i32) -> ContainerLayout {
    let mut layout = ContainerLayout::new(gui_width, gui_height);
    layout.title_label_x = TITLE_LABEL_X;
    layout.title_label_y = TITLE_LABEL_Y;
    layout
}

pub fn recipe_button_rect(gui_width: i32, gui_height: i32) -> (i32, i32, i32, i32) {
    let layout = layout(gui_width, gui_height);
    (
        layout.left_pos + RECIPE_BUTTON_DX,
        gui_height / 2 + RECIPE_BUTTON_DY,
        RECIPE_BUTTON_WIDTH,
        RECIPE_BUTTON_HEIGHT,
    )
}

pub fn portrait_rect(gui_width: i32, gui_height: i32) -> (i32, i32, i32, i32) {
    let layout = layout(gui_width, gui_height);
    (
        layout.left_pos + PORTRAIT_X0,
        layout.top_pos + PORTRAIT_Y0,
        layout.left_pos + PORTRAIT_X1,
        layout.top_pos + PORTRAIT_Y1,
    )
}

/// OG item icon classification (items/*.json +
/// models/block/*.json traced 2026-12-31, fix batch I):
/// block items use the block model (isometric gui display
/// rotation [30,225,0], translation [0,0,0], scale 0.625,
/// gui_light side — models/block/block.json); generated
/// items (buckets, cross plants via models/item/*,
/// leaf_litter) draw their flat sprite full-slot
/// (models/item/generated.json, gui_light front).
/// Every item in CreativeModeTabs display contents and
/// every tab icon item is classified here; I audit found
/// 35/49 tab items previously unclassified (invisible
/// slots on device). Cube parents traced per item:
/// cube_all (stone/dirt/terracotta/ice/…), cube_column
/// (logs end/side, bookshelf oak_planks/bookshelf),
/// cube_bottom_top (red_sandstone), leaves (oak/spruce
/// constant tint, poplar leaves cube_all untinted),
/// template_command_block (up/side = command_block_side,
/// north/front = command_block_front on the right
/// visible face, east/side on the left).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ItemIcon {
    Block {
        top: &'static str,
        side: &'static str,
        /// Right visible face texture when it differs
        /// from `side` (command_block front).
        right: Option<&'static str>,
        overlay: Option<&'static str>,
        /// RGB tint for top/overlay faces.
        tint: [f32; 3],
        /// Tint applies to side faces too (leaves).
        tint_side: bool,
        /// Cutout/translucent model (leaves/glass/ice):
        /// far inner faces show through holes/centre in
        /// OG (all 6 element faces drawn with depth).
        see_through: bool,
    },
    Flat(&'static str),
    /// item/generated sprite with an items/*.json tint
    /// (short_grass grass tint temp 0.5 downfall 1.0).
    FlatTinted(&'static str, [f32; 3]),
    /// Chest special model (items/chest.json
    /// minecraft:special, base item/chest ->
    /// item/template_chest display.gui rotation
    /// [30,45,0] scale 0.625; ChestModel single-body
    /// boxes bottom/lid/lock on entity/chest/normal).
    /// Rendered isometric by gui_graphics_extractor,
    /// never a flat front crop.
    Chest,
}

const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
/// Grass item tint: colormap grass temp 0.5 downfall 1.0
/// = #7cbd6b (sampled JAR colormap).
const GRASS_ITEM_TINT: [f32; 3] = [
    0x7c as f32 / 255.0,
    0xbd as f32 / 255.0,
    0x6b as f32 / 255.0,
];
/// Oak leaves item tint: constant -12012264 = #48b518
/// (items/oak_leaves.json); plains foliage #77ab2f is the
/// in-world biome tint.
const LEAVES_ITEM_TINT: [f32; 3] = [
    0x48 as f32 / 255.0,
    0xb5 as f32 / 255.0,
    0x18 as f32 / 255.0,
];
/// Spruce leaves item tint: constant -10380959 = #619961
/// (items/spruce_leaves.json).
const SPRUCE_LEAVES_ITEM_TINT: [f32; 3] = [
    0x61 as f32 / 255.0,
    0x99 as f32 / 255.0,
    0x61 as f32 / 255.0,
];

pub fn item_icon_kind(item_id: i32) -> Option<ItemIcon> {
    use crate::net::minecraft::world::item::items;
    let block = |top, side| {
        Some(ItemIcon::Block {
            top,
            side,
            right: None,
            overlay: None,
            tint: WHITE,
            tint_side: false,
            see_through: false,
        })
    };
    // cube_all: top == side == the one texture.
    let cube = |tex| block(tex, tex);
    let leaves = |tex, tint| {
        Some(ItemIcon::Block {
            top: tex,
            side: tex,
            right: None,
            overlay: None,
            tint,
            tint_side: true,
            see_through: true,
        })
    };
    match item_id {
        items::GRASS_BLOCK => Some(ItemIcon::Block {
            top: "block/grass_block_top",
            side: "block/grass_block_side",
            right: None,
            overlay: Some("block/grass_block_side_overlay"),
            tint: GRASS_ITEM_TINT,
            tint_side: false,
            see_through: false,
        }),
        items::DIRT => cube("block/dirt"),
        items::COARSE_DIRT => cube("block/coarse_dirt"),
        items::STONE => cube("block/stone"),
        items::COBBLESTONE => cube("block/cobblestone"),
        items::OAK_PLANKS => cube("block/oak_planks"),
        items::OAK_LOG => block("block/oak_log_top", "block/oak_log"),
        items::SPRUCE_LOG => block("block/spruce_log_top", "block/spruce_log"),
        items::POPLAR_LOG => block("block/poplar_log_top", "block/poplar_log"),
        items::OAK_LEAVES => leaves("block/oak_leaves", LEAVES_ITEM_TINT),
        items::SPRUCE_LEAVES => leaves("block/spruce_leaves", SPRUCE_LEAVES_ITEM_TINT),
        // Poplar leaves: cube_all, no item tint (items/*.json).
        items::RED_POPLAR_LEAVES => cube("block/red_poplar_leaves"),
        items::ORANGE_POPLAR_LEAVES => cube("block/orange_poplar_leaves"),
        items::YELLOW_POPLAR_LEAVES => cube("block/yellow_poplar_leaves"),
        items::GLASS => Some(ItemIcon::Block {
            top: "block/glass",
            side: "block/glass",
            right: None,
            overlay: None,
            tint: WHITE,
            tint_side: false,
            see_through: true,
        }),
        items::SAND => cube("block/sand"),
        items::RED_SAND => cube("block/red_sand"),
        // cube_bottom_top: top/bottom/side traced.
        items::RED_SANDSTONE => block("block/red_sandstone_top", "block/red_sandstone"),
        items::ICE => Some(ItemIcon::Block {
            top: "block/ice",
            side: "block/ice",
            right: None,
            overlay: None,
            tint: WHITE,
            tint_side: false,
            see_through: true,
        }),
        items::PACKED_ICE => cube("block/packed_ice"),
        items::BLUE_ICE => cube("block/blue_ice"),
        // snow_block model texture is block/snow.
        items::SNOW_BLOCK => cube("block/snow"),
        items::TERRACOTTA => cube("block/terracotta"),
        items::WHITE_TERRACOTTA => cube("block/white_terracotta"),
        items::ORANGE_TERRACOTTA => cube("block/orange_terracotta"),
        items::MAGENTA_TERRACOTTA => cube("block/magenta_terracotta"),
        items::LIGHT_BLUE_TERRACOTTA => cube("block/light_blue_terracotta"),
        items::YELLOW_TERRACOTTA => cube("block/yellow_terracotta"),
        items::LIME_TERRACOTTA => cube("block/lime_terracotta"),
        items::PINK_TERRACOTTA => cube("block/pink_terracotta"),
        items::GRAY_TERRACOTTA => cube("block/gray_terracotta"),
        items::LIGHT_GRAY_TERRACOTTA => cube("block/light_gray_terracotta"),
        items::CYAN_TERRACOTTA => cube("block/cyan_terracotta"),
        items::PURPLE_TERRACOTTA => cube("block/purple_terracotta"),
        items::BLUE_TERRACOTTA => cube("block/blue_terracotta"),
        items::BROWN_TERRACOTTA => cube("block/brown_terracotta"),
        items::GREEN_TERRACOTTA => cube("block/green_terracotta"),
        items::RED_TERRACOTTA => cube("block/red_terracotta"),
        items::BLACK_TERRACOTTA => cube("block/black_terracotta"),
        items::BEDROCK => cube("block/bedrock"),
        items::OBSIDIAN => cube("block/obsidian"),
        // Cross plants: items/*.json -> models/item/*
        // generated flat sprite of the block texture.
        items::POPLAR_SAPLING => Some(ItemIcon::Flat("block/poplar_sapling")),
        items::SHORT_GRASS => Some(ItemIcon::FlatTinted("block/short_grass", GRASS_ITEM_TINT)),
        items::RED_SHRUB => Some(ItemIcon::Flat("block/red_shrub")),
        items::BROWN_MUSHROOM => Some(ItemIcon::Flat("block/brown_mushroom")),
        items::LEAF_LITTER => Some(ItemIcon::Flat("item/leaf_litter")),
        items::BUCKET => Some(ItemIcon::Flat("item/bucket")),
        items::WATER_BUCKET => Some(ItemIcon::Flat("item/water_bucket")),
        items::LAVA_BUCKET => Some(ItemIcon::Flat("item/lava_bucket")),
        _ => None,
    }
}

/// Tab icon item classification (CreativeModeTabs icon
/// ItemStacks, ItemTabButton draws the item model, not a
/// flat texture): bricks/cyan_wool cube_all, grass_block
/// as above, bookshelf cube_column (end oak_planks),
/// command_block template_command_block (cube_directional:
/// up/east/west = side, north = front, south = back;
/// gui [30,225,0] shows east=left, north=right, up=top;
/// front/side textures are 16x64 animated strips,
/// frametime 10 interpolate — icon UVs use frame 0,
/// animation deferred). Flat tab icons
/// (oak_sign/redstone/compass/pickaxe/sword/apple/ingot/
/// spawn egg) are item/generated sprites (compass_16 is
/// the no-lodestone range_dispatch frame); the chest
/// icon is the special entity model (ItemIcon::Chest).
pub fn tab_icon_kind(icon_texture: &str) -> Option<ItemIcon> {
    let cube = |tex| {
        Some(ItemIcon::Block {
            top: tex,
            side: tex,
            right: None,
            overlay: None,
            tint: WHITE,
            tint_side: false,
            see_through: false,
        })
    };
    match icon_texture {
        "block/bricks" => cube("block/bricks"),
        "block/cyan_wool" => cube("block/cyan_wool"),
        "block/grass_block_side" => {
            item_icon_kind(crate::net::minecraft::world::item::items::GRASS_BLOCK)
        }
        "block/bookshelf" => Some(ItemIcon::Block {
            top: "block/oak_planks",
            side: "block/bookshelf",
            right: None,
            overlay: None,
            tint: WHITE,
            tint_side: false,
            see_through: false,
        }),
        "block/command_block_front" => Some(ItemIcon::Block {
            top: "block/command_block_side",
            side: "block/command_block_side",
            right: Some("block/command_block_front"),
            overlay: None,
            tint: WHITE,
            tint_side: false,
            see_through: false,
        }),
        "entity/chest/normal" => Some(ItemIcon::Chest),
        _ => None,
    }
}

/// Flat starter item icon texture (legacy helper; the
/// side texture for block items, the sprite for flat).
pub fn item_icon(item_id: i32) -> Option<&'static str> {
    match item_icon_kind(item_id) {
        Some(ItemIcon::Block { side, .. }) => Some(side),
        Some(ItemIcon::Flat(tex)) | Some(ItemIcon::FlatTinted(tex, _)) => Some(tex),
        Some(ItemIcon::Chest) => Some("entity/chest/normal"),
        None => None,
    }
}
