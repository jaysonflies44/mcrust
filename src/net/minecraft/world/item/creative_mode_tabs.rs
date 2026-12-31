//! Port of `net.minecraft.world.item.CreativeModeTabs` —
//! G5, TESTED_PARTIAL. Decompiled individually (1,838
//! lines) + bytecode-checked 2026-12-31
//! (tools/evidence_g5.py).
//!
//! All 14 tabs in OG registration order with exact
//! row/column/title/icon/alignedRight/type/background:
//! TOP 0 building_blocks, 1 colored_blocks, 2
//! natural_blocks, 3 functional_blocks, 4 redstone_blocks,
//! 5 hotbar (alignedRight, HOTBAR), 6 search
//! (alignedRight, SEARCH, tab_item_search background);
//! BOTTOM 0 tools_and_utilities, 1 combat, 2
//! food_and_drinks, 3 ingredients, 4 spawn_eggs, 5
//! op_blocks (alignedRight), 6 inventory (alignedRight,
//! INVENTORY, tab_inventory background, hideTitle,
//! noScrollBar). Default tab = building_blocks.
//!
//! Display contents: the OG accept() order filtered to
//! the starter item set (the only defined items; every
//! other OG entry is a reserved item and is omitted,
//! never invented). Verified starter assignments:
//! Building oak_log, oak_planks, stone, cobblestone;
//! Colored glass; Natural grass_block, dirt, sand,
//! stone, oak_log, oak_leaves, bedrock. Functional,
//! Redstone, Tools, Combat, Food, Ingredients, Spawn
//! Eggs and Operator have no starter entries and render
//! honestly empty (operator contents additionally need
//! hasPermissions in OG; no operator items are defined).
//! Search contents = dedup union of category tabs in
//! registration order (OG ItemStackLinkedSet semantics).

use super::creative_mode_tab::CreativeModeTab;
use super::creative_mode_tab__row::Row;
use super::creative_mode_tab__type::Type;
use super::item_stack::ItemStack;
use super::items;

const BUILDING_ITEMS: &[i32] = &[
    items::OAK_LOG,
    items::OAK_PLANKS,
    // J: spruce wood group follows oak, poplar group later
    // (after mangrove); starter-filtered to the logs.
    items::SPRUCE_LOG,
    items::POPLAR_LOG,
    items::STONE,
    items::COBBLESTONE,
    // H: OG building accept order continues ... SANDSTONE
    // group, RED_SANDSTONE group, ... PACKED_ICE group,
    // SNOW, SNOW_BLOCK ... (starter-filtered).
    items::RED_SANDSTONE,
    items::PACKED_ICE,
    items::SNOW_BLOCK,
];
/// H: OG colored accept order: wool/carpet groups (none
/// defined), TERRACOTTA, DYED_TERRACOTTA in
/// gameplayColorOrder (white, light_gray, gray, black,
/// brown, red, orange, yellow, lime, green, cyan,
/// light_blue, blue, purple, magenta, pink), concrete/
/// glazed groups (none defined), GLASS.
const COLORED_ITEMS: &[i32] = &[
    items::TERRACOTTA,
    items::WHITE_TERRACOTTA,
    items::LIGHT_GRAY_TERRACOTTA,
    items::GRAY_TERRACOTTA,
    items::BLACK_TERRACOTTA,
    items::BROWN_TERRACOTTA,
    items::RED_TERRACOTTA,
    items::ORANGE_TERRACOTTA,
    items::YELLOW_TERRACOTTA,
    items::LIME_TERRACOTTA,
    items::GREEN_TERRACOTTA,
    items::CYAN_TERRACOTTA,
    items::LIGHT_BLUE_TERRACOTTA,
    items::BLUE_TERRACOTTA,
    items::PURPLE_TERRACOTTA,
    items::MAGENTA_TERRACOTTA,
    items::PINK_TERRACOTTA,
    items::GLASS,
];
/// Natural OG accept order, starter-filtered (G10 adds
/// obsidian after stone: ... STONE ... MAGMA_BLOCK,
/// OBSIDIAN, CRYING_OBSIDIAN ... OAK_LOG ... BEDROCK).
const NATURAL_ITEMS: &[i32] = &[
    items::GRASS_BLOCK,
    items::DIRT,
    // J: DIRT_PATH (undefined) then COARSE_DIRT.
    items::COARSE_DIRT,
    items::SAND,
    // H: OG natural order ... SAND, SANDSTONE, RED_SAND,
    // RED_SANDSTONE, ICE, PACKED_ICE, BLUE_ICE, ...,
    // SNOW_BLOCK, SNOW, ..., STONE ...
    items::RED_SAND,
    items::RED_SANDSTONE,
    items::ICE,
    items::PACKED_ICE,
    items::BLUE_ICE,
    items::SNOW_BLOCK,
    items::STONE,
    items::OBSIDIAN,
    items::OAK_LOG,
    // J natural order: logs (oak, spruce, ..., poplar),
    // leaves (oak, spruce, ..., red/orange/yellow poplar),
    // saplings (..., poplar), brown_mushroom, short_grass,
    // red_shrub, ..., leaf_litter, ..., bedrock last.
    items::SPRUCE_LOG,
    items::POPLAR_LOG,
    items::OAK_LEAVES,
    items::SPRUCE_LEAVES,
    items::RED_POPLAR_LEAVES,
    items::ORANGE_POPLAR_LEAVES,
    items::YELLOW_POPLAR_LEAVES,
    items::POPLAR_SAPLING,
    items::BROWN_MUSHROOM,
    items::SHORT_GRASS,
    items::RED_SHRUB,
    items::LEAF_LITTER,
    items::BEDROCK,
];
const NO_ITEMS: &[i32] = &[];
/// OG tools_and_utilities accept order (starter-filtered,
/// G9+G10): ... BUCKET, WATER_BUCKET, cod_bucket,
/// salmon_bucket, tropical_fish_bucket, pufferfish_bucket,
/// axolotl_bucket, tadpole_bucket, sulfur_cube_bucket,
/// LAVA_BUCKET, powder_snow_bucket... — only bucket,
/// water_bucket and lava_bucket are defined starters, so
/// lava_bucket follows water_bucket here.
const TOOLS_ITEMS: &[i32] = &[items::BUCKET, items::WATER_BUCKET, items::LAVA_BUCKET];

#[allow(clippy::too_many_arguments)]
const fn tab(
    id: &'static str,
    display_name_key: &'static str,
    row: Row,
    column: i32,
    tab_type: Type,
    aligned_right: bool,
    can_scroll: bool,
    show_title: bool,
    background_texture: &'static str,
    icon_item_name: &'static str,
    icon_texture: &'static str,
    display_items: &'static [i32],
) -> CreativeModeTab {
    CreativeModeTab {
        id,
        display_name_key,
        row,
        column,
        tab_type,
        aligned_right,
        can_scroll,
        show_title,
        background_texture,
        icon_item_name,
        icon_texture,
        display_items,
    }
}

const ITEMS_BG: &str = "container/creative_inventory/tab_items";

pub const BUILDING_BLOCKS: usize = 0;
pub const COLORED_BLOCKS: usize = 1;
pub const NATURAL_BLOCKS: usize = 2;
pub const FUNCTIONAL_BLOCKS: usize = 3;
pub const REDSTONE_BLOCKS: usize = 4;
pub const HOTBAR: usize = 5;
pub const SEARCH: usize = 6;
pub const TOOLS_AND_UTILITIES: usize = 7;
pub const COMBAT: usize = 8;
pub const FOOD_AND_DRINKS: usize = 9;
pub const INGREDIENTS: usize = 10;
pub const SPAWN_EGGS: usize = 11;
pub const OP_BLOCKS: usize = 12;
pub const INVENTORY: usize = 13;

/// OG registration order (registry stream order).
pub const TABS: [CreativeModeTab; 14] = [
    tab(
        "building_blocks",
        "itemGroup.buildingBlocks",
        Row::Top,
        0,
        Type::Category,
        false,
        true,
        true,
        ITEMS_BG,
        "bricks",
        "block/bricks",
        BUILDING_ITEMS,
    ),
    tab(
        "colored_blocks",
        "itemGroup.coloredBlocks",
        Row::Top,
        1,
        Type::Category,
        false,
        true,
        true,
        ITEMS_BG,
        "cyan_wool",
        "block/cyan_wool",
        COLORED_ITEMS,
    ),
    tab(
        "natural_blocks",
        "itemGroup.natural",
        Row::Top,
        2,
        Type::Category,
        false,
        true,
        true,
        ITEMS_BG,
        "grass_block",
        "block/grass_block_side",
        NATURAL_ITEMS,
    ),
    tab(
        "functional_blocks",
        "itemGroup.functional",
        Row::Top,
        3,
        Type::Category,
        false,
        true,
        true,
        ITEMS_BG,
        "oak_sign",
        "item/oak_sign",
        NO_ITEMS,
    ),
    tab(
        "redstone_blocks",
        "itemGroup.redstone",
        Row::Top,
        4,
        Type::Category,
        false,
        true,
        true,
        ITEMS_BG,
        "redstone",
        "item/redstone",
        NO_ITEMS,
    ),
    tab(
        "hotbar",
        "itemGroup.hotbar",
        Row::Top,
        5,
        Type::Hotbar,
        true,
        true,
        true,
        ITEMS_BG,
        "bookshelf",
        "block/bookshelf",
        NO_ITEMS,
    ),
    tab(
        "search",
        "itemGroup.search",
        Row::Top,
        6,
        Type::Search,
        true,
        true,
        true,
        "container/creative_inventory/tab_item_search",
        "compass",
        // Flat frame substitute for the animated compass
        // item model (stated; 3D/animated models deferred).
        "item/compass_16",
        NO_ITEMS,
    ),
    tab(
        "tools_and_utilities",
        "itemGroup.tools",
        Row::Bottom,
        0,
        Type::Category,
        false,
        true,
        true,
        ITEMS_BG,
        "diamond_pickaxe",
        "item/diamond_pickaxe",
        TOOLS_ITEMS,
    ),
    tab(
        "combat",
        "itemGroup.combat",
        Row::Bottom,
        1,
        Type::Category,
        false,
        true,
        true,
        ITEMS_BG,
        "netherite_sword",
        "item/netherite_sword",
        NO_ITEMS,
    ),
    tab(
        "food_and_drinks",
        "itemGroup.foodAndDrink",
        Row::Bottom,
        2,
        Type::Category,
        false,
        true,
        true,
        ITEMS_BG,
        "golden_apple",
        "item/golden_apple",
        NO_ITEMS,
    ),
    tab(
        "ingredients",
        "itemGroup.ingredients",
        Row::Bottom,
        3,
        Type::Category,
        false,
        true,
        true,
        ITEMS_BG,
        "iron_ingot",
        "item/iron_ingot",
        NO_ITEMS,
    ),
    tab(
        "spawn_eggs",
        "itemGroup.spawnEggs",
        Row::Bottom,
        4,
        Type::Category,
        false,
        true,
        true,
        ITEMS_BG,
        "creeper_spawn_egg",
        "item/creeper_spawn_egg",
        NO_ITEMS,
    ),
    tab(
        "op_blocks",
        "itemGroup.op",
        Row::Bottom,
        5,
        Type::Category,
        true,
        true,
        true,
        ITEMS_BG,
        "command_block",
        "block/command_block_front",
        NO_ITEMS,
    ),
    tab(
        "inventory",
        "itemGroup.inventory",
        Row::Bottom,
        6,
        Type::Inventory,
        true,
        false,
        false,
        "container/creative_inventory/tab_inventory",
        "chest",
        // Chest has no flat item texture in OG: special
        // entity model, drawn isometric (ItemIcon::Chest).
        "entity/chest/normal",
        NO_ITEMS,
    ),
];

/// OG tabs(): shouldDisplay-filtered. McRust renders all
/// TABS (DECISIONS G5); kept exact for tests/evidence.
pub fn tabs() -> Vec<&'static CreativeModeTab> {
    TABS.iter().filter(|t| t.should_display()).collect()
}

pub fn all_tabs() -> &'static [CreativeModeTab; 14] {
    &TABS
}

/// OG getDefaultTab: building_blocks.
pub fn get_default_tab() -> &'static CreativeModeTab {
    &TABS[BUILDING_BLOCKS]
}

pub fn search_tab() -> &'static CreativeModeTab {
    &TABS[SEARCH]
}

/// Search-tab display items: dedup union of every
/// non-search tab's search contents in registration
/// order (OG displayItems generator for SEARCH).
pub fn search_display_items() -> Vec<ItemStack> {
    let mut out: Vec<ItemStack> = Vec::new();
    for tab in TABS.iter() {
        if tab.tab_type == Type::Search {
            continue;
        }
        for id in tab.display_items {
            if !out.iter().any(|s| s.get_item_id() == *id) {
                out.push(ItemStack::of(*id));
            }
        }
    }
    out
}

/// Tabs (non-search) whose search contents contain the
/// stack — OG tooltip provider tab-name lines.
pub fn containing_tabs(stack: ItemStack) -> Vec<&'static CreativeModeTab> {
    TABS.iter()
        .filter(|t| t.tab_type != Type::Search && t.contains(stack))
        .collect()
}
