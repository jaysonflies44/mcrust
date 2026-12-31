//! C5: official client-JAR data extraction (master prompt §16).
//!
//! Evidence (tools/evidence_c5.py): the official asset index (36)
//! does NOT carry block textures/models/blockstates — those ship
//! inside the client JAR, exactly as the OG launcher obtains them.
//! So the on-device download is: version manifest → version
//! metadata → `downloads.client` JAR (SHA-1 + size verified against
//! live metadata before any byte is used) → extract only the
//! starter-scope entries into the app cache. Nothing proprietary is
//! embedded in the APK or source tree; a failed verification is an
//! error with a retry path, never a fake/missing texture.
//!
//! Transport decision (DECISIONS.md C5): Android Java
//! `HttpURLConnection` (platform TLS, zero crates) downloads to a
//! cache file; this module verifies + extracts in Rust. ureq was
//! rejected: ~55 crates / ~2.1 MB .so (B4 measurement) for what the
//! platform already provides.

use std::fs;
use std::path::{Path, PathBuf};

use super::assets::verify_bytes;
use super::zip::ZipArchive;

/// Starter blocks whose blockstate/model/texture data C5 extracts.
pub const STARTER_BLOCKS: [&str; 49] = [
    "air",
    "grass_block",
    "dirt",
    "stone",
    "cobblestone",
    "oak_planks",
    "oak_log",
    "oak_leaves",
    "glass",
    "sand",
    "bedrock",
    // G9 water (LiquidBlock, fluid-rendered).
    "water",
    // G10 lava (LiquidBlock, fluid-rendered) + obsidian.
    "lava",
    "obsidian",
    // H badlands/snow surface set.
    "red_sand",
    "ice",
    "snow_block",
    "white_terracotta",
    "orange_terracotta",
    "magenta_terracotta",
    "light_blue_terracotta",
    "yellow_terracotta",
    "lime_terracotta",
    "pink_terracotta",
    "gray_terracotta",
    "light_gray_terracotta",
    "cyan_terracotta",
    "purple_terracotta",
    "blue_terracotta",
    "brown_terracotta",
    "green_terracotta",
    "red_terracotta",
    "black_terracotta",
    "terracotta",
    "packed_ice",
    "red_sandstone",
    "blue_ice",
    // J dappled_forest surface/vegetation set.
    "coarse_dirt",
    "poplar_sapling",
    "spruce_log",
    "poplar_log",
    "spruce_leaves",
    "red_poplar_leaves",
    "orange_poplar_leaves",
    "yellow_poplar_leaves",
    "short_grass",
    "red_shrub",
    "brown_mushroom",
    "leaf_litter",
];

/// Entry prefixes extracted from the verified client JAR: starter
/// blockstates/models/textures + colormaps (tint) + the worldgen
/// data the C3 generator consumes + overworld dimension type.
/// Everything else in the JAR is left unextracted.
const EXTRACT_PREFIXES: [&str; 10] = [
    "assets/minecraft/models/block/",
    "data/minecraft/worldgen/density_function/",
    "data/minecraft/worldgen/noise/",
    "data/minecraft/worldgen/noise_settings/",
    "data/minecraft/worldgen/material_rule/",
    "data/minecraft/worldgen/material_condition/",
    // G8: full biome data, placed features, biome-source lists.
    "data/minecraft/worldgen/biome/",
    "data/minecraft/worldgen/placed_feature/",
    "data/minecraft/worldgen/carver/",
    "data/minecraft/worldgen/multi_noise_biome_source_parameter_list/",
];

const EXTRACT_FILES: [&str; 177] = [
    "data/minecraft/dimension_type/overworld.json",
    "assets/minecraft/textures/colormap/grass.png",
    "assets/minecraft/textures/colormap/foliage.png",
    // J dry-foliage colormap (leaf_litter tint).
    "assets/minecraft/textures/colormap/dry_foliage.png",
    // C8 menu/HUD (OG JAR entries; panorama faces are asset
    // -index objects downloaded separately by the Activity).
    "assets/minecraft/lang/en_us.json",
    "assets/minecraft/texts/splashes.txt",
    "assets/minecraft/font/include/default.json",
    "assets/minecraft/font/include/space.json",
    "assets/minecraft/textures/font/ascii.png",
    "assets/minecraft/textures/gui/title/background/panorama_overlay.png",
    "assets/minecraft/textures/block/oak_log_top.png",
    "assets/minecraft/textures/block/grass_block_side_overlay.png",
    "assets/minecraft/textures/block/grass_block_top.png",
    "assets/minecraft/textures/gui/sprites/widget/button.png",
    "assets/minecraft/textures/gui/sprites/widget/button_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/button_disabled.png",
    "assets/minecraft/textures/gui/sprites/hud/crosshair.png",
    "assets/minecraft/textures/gui/sprites/hud/hotbar.png",
    "assets/minecraft/textures/gui/sprites/hud/hotbar_selection.png",
    "assets/minecraft/textures/gui/menu_background.png",
    "assets/minecraft/textures/gui/inworld_menu_background.png",
    // G1 exact-OG title/select/create sprites.
    "assets/minecraft/textures/gui/sprites/widget/text_field.png",
    "assets/minecraft/textures/gui/sprites/widget/text_field_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/tab.png",
    "assets/minecraft/textures/gui/sprites/widget/tab_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/tab_selected.png",
    "assets/minecraft/textures/gui/sprites/widget/tab_selected_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/scroller.png",
    "assets/minecraft/textures/gui/sprites/widget/scroller_background.png",
    "assets/minecraft/textures/gui/sprites/icon/language.png",
    "assets/minecraft/textures/gui/sprites/icon/accessibility.png",
    "assets/minecraft/textures/gui/sprites/friends/friends.png",
    "assets/minecraft/textures/gui/sprites/world_list/join.png",
    "assets/minecraft/textures/gui/sprites/world_list/join_highlighted.png",
    "assets/minecraft/textures/gui/sprites/world_list/error.png",
    "assets/minecraft/textures/gui/sprites/world_list/error_highlighted.png",
    "assets/minecraft/textures/misc/unknown_pack.png",
    "assets/minecraft/textures/gui/menu_list_background.png",
    "assets/minecraft/textures/gui/header_separator.png",
    "assets/minecraft/textures/gui/footer_separator.png",
    "assets/minecraft/textures/gui/tab_header_background.png",
    // G2 options-tree sprites.
    "assets/minecraft/textures/gui/sprites/widget/slider.png",
    "assets/minecraft/textures/gui/sprites/widget/slider_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/slider_handle.png",
    "assets/minecraft/textures/gui/sprites/widget/slider_handle_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/checkbox.png",
    "assets/minecraft/textures/gui/sprites/widget/checkbox_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/checkbox_selected.png",
    "assets/minecraft/textures/gui/sprites/widget/checkbox_selected_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/locked_button.png",
    "assets/minecraft/textures/gui/sprites/widget/locked_button_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/locked_button_disabled.png",
    "assets/minecraft/textures/gui/sprites/widget/unlocked_button.png",
    "assets/minecraft/textures/gui/sprites/widget/unlocked_button_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/unlocked_button_disabled.png",
    // G3 survival HUD sprites (hearts/food/armor/air/XP).
    "assets/minecraft/textures/gui/sprites/hud/heart/container.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/container_blinking.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/container_hardcore.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/container_hardcore_blinking.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/full.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/full_blinking.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/half.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/half_blinking.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/hardcore_full.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/hardcore_full_blinking.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/hardcore_half.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/hardcore_half_blinking.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/absorbing_full.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/absorbing_half.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/absorbing_hardcore_full.png",
    "assets/minecraft/textures/gui/sprites/hud/heart/absorbing_hardcore_half.png",
    "assets/minecraft/textures/gui/sprites/hud/food_empty.png",
    "assets/minecraft/textures/gui/sprites/hud/food_half.png",
    "assets/minecraft/textures/gui/sprites/hud/food_full.png",
    "assets/minecraft/textures/gui/sprites/hud/food_empty_hunger.png",
    "assets/minecraft/textures/gui/sprites/hud/food_half_hunger.png",
    "assets/minecraft/textures/gui/sprites/hud/food_full_hunger.png",
    "assets/minecraft/textures/gui/sprites/hud/armor_empty.png",
    "assets/minecraft/textures/gui/sprites/hud/armor_half.png",
    "assets/minecraft/textures/gui/sprites/hud/armor_full.png",
    "assets/minecraft/textures/gui/sprites/hud/air.png",
    "assets/minecraft/textures/gui/sprites/hud/air_bursting.png",
    "assets/minecraft/textures/gui/sprites/hud/air_empty.png",
    "assets/minecraft/textures/gui/sprites/hud/experience_bar_background.png",
    "assets/minecraft/textures/gui/sprites/hud/experience_bar_progress.png",
    // G4 survival inventory + pause icons + player
    // portrait skin (runtime-extracted only).
    "assets/minecraft/textures/gui/container/inventory.png",
    "assets/minecraft/textures/gui/sprites/container/slot/helmet.png",
    "assets/minecraft/textures/gui/sprites/container/slot/chestplate.png",
    "assets/minecraft/textures/gui/sprites/container/slot/leggings.png",
    "assets/minecraft/textures/gui/sprites/container/slot/boots.png",
    "assets/minecraft/textures/gui/sprites/container/slot/shield.png",
    "assets/minecraft/textures/gui/sprites/pause_menu/other_players.png",
    "assets/minecraft/textures/gui/sprites/pause_menu/feedback.png",
    "assets/minecraft/textures/gui/sprites/pause_menu/bug.png",
    "assets/minecraft/textures/gui/sprites/recipe_book/button.png",
    "assets/minecraft/textures/entity/player/wide/steve.png",
    // G5 creative inventory backgrounds, tab sprites,
    // scroller + tab-icon/paper/chest textures
    // (runtime-extracted only).
    "assets/minecraft/textures/gui/container/creative_inventory/tab_items.png",
    "assets/minecraft/textures/gui/container/creative_inventory/tab_item_search.png",
    "assets/minecraft/textures/gui/container/creative_inventory/tab_inventory.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/scroller.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/scroller_disabled.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_1.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_2.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_3.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_4.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_5.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_6.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_selected_7.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_1.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_2.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_3.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_4.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_5.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_6.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_top_unselected_7.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_1.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_2.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_3.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_4.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_5.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_6.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_selected_7.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_1.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_2.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_3.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_4.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_5.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_6.png",
    "assets/minecraft/textures/gui/sprites/container/creative_inventory/tab_bottom_unselected_7.png",
    "assets/minecraft/textures/block/bricks.png",
    "assets/minecraft/textures/block/cyan_wool.png",
    "assets/minecraft/textures/item/oak_sign.png",
    "assets/minecraft/textures/item/redstone.png",
    "assets/minecraft/textures/block/bookshelf.png",
    "assets/minecraft/textures/item/compass_16.png",
    "assets/minecraft/textures/item/diamond_pickaxe.png",
    "assets/minecraft/textures/item/netherite_sword.png",
    "assets/minecraft/textures/item/golden_apple.png",
    "assets/minecraft/textures/item/iron_ingot.png",
    "assets/minecraft/textures/item/creeper_spawn_egg.png",
    "assets/minecraft/textures/block/command_block_front.png",
    "assets/minecraft/textures/item/paper.png",
    "assets/minecraft/textures/entity/chest/normal.png",
    // G7 player/sky/shadow/day-cycle runtime assets.
    "assets/minecraft/textures/entity/player/slim/steve.png",
    "assets/minecraft/textures/environment/celestial/sun.png",
    "assets/minecraft/textures/environment/celestial/moon/full_moon.png",
    "assets/minecraft/textures/environment/celestial/moon/waning_gibbous.png",
    "assets/minecraft/textures/environment/celestial/moon/third_quarter.png",
    "assets/minecraft/textures/environment/celestial/moon/waning_crescent.png",
    "assets/minecraft/textures/environment/celestial/moon/new_moon.png",
    "assets/minecraft/textures/environment/celestial/moon/waxing_crescent.png",
    "assets/minecraft/textures/environment/celestial/moon/first_quarter.png",
    "assets/minecraft/textures/environment/celestial/moon/waxing_gibbous.png",
    "assets/minecraft/textures/misc/shadow.png",
    "data/minecraft/timeline/day.json",
    // G9 water overlay + bucket items (runtime-extracted).
    "assets/minecraft/textures/misc/underwater.png",
    "assets/minecraft/textures/item/bucket.png",
    "assets/minecraft/textures/item/water_bucket.png",
    "assets/minecraft/models/item/bucket.json",
    "assets/minecraft/models/item/water_bucket.json",
    "assets/minecraft/items/bucket.json",
    "assets/minecraft/items/water_bucket.json",
    // G10 lava bucket item + obsidian item model.
    "assets/minecraft/textures/item/lava_bucket.png",
    "assets/minecraft/models/item/lava_bucket.json",
    "assets/minecraft/items/lava_bucket.json",
    // H GUI additions (0.16.1 fix: registered in
    // gui_assets.rs but missing here, so extraction
    // never produced them and GUI load failed on
    // device; audit test h_extract covers this).
    "assets/minecraft/textures/gui/sprites/container/slot_highlight_back.png",
    "assets/minecraft/textures/gui/sprites/container/slot_highlight_front.png",
    "assets/minecraft/textures/gui/title/minecraft.png",
    "assets/minecraft/textures/gui/title/edition.png",
    "assets/minecraft/textures/misc/unknown_server.png",
    // Fix batch I GUI textures (tooltip, inworld
    // list/separators, leaf_litter item, command block
    // side; icon block textures ride TEXTURES below).
    "assets/minecraft/textures/block/command_block_side.png",
    "assets/minecraft/textures/item/leaf_litter.png",
    "assets/minecraft/textures/gui/sprites/tooltip/background.png",
    "assets/minecraft/textures/gui/sprites/tooltip/frame.png",
    "assets/minecraft/textures/gui/inworld_menu_list_background.png",
    "assets/minecraft/textures/gui/inworld_header_separator.png",
    "assets/minecraft/textures/gui/inworld_footer_separator.png",
];

/// True when a JAR entry is in the extraction
/// whitelist (public for the gui_assets audit test).
pub fn is_wanted_entry(name: &str) -> bool {
    wanted(name)
}

fn wanted(name: &str) -> bool {
    if EXTRACT_FILES.contains(&name) {
        return true;
    }
    if EXTRACT_PREFIXES.iter().any(|p| name.starts_with(p)) {
        return name.ends_with(".json");
    }
    for block in STARTER_BLOCKS {
        if name == format!("assets/minecraft/blockstates/{block}.json") {
            return true;
        }
    }
    // Starter textures only (exact set verified by evidence_c5.py).
    const TEXTURES: [&str; 60] = [
        "dirt",
        "grass_block_top",
        "grass_block_side",
        "grass_block_side_overlay",
        "grass_block_snow",
        "stone",
        "cobblestone",
        "oak_planks",
        "oak_log",
        "oak_log_top",
        "oak_leaves",
        "glass",
        "sand",
        "bedrock",
        // G9 animated water textures (+ mcmeta).
        "water_still",
        "water_flow",
        "water_overlay",
        // G10 animated lava textures + obsidian + fire
        // overlay sprite (+ mcmeta).
        "lava_still",
        "lava_flow",
        "obsidian",
        "fire_1",
        // H badlands/snow surface textures (snow_block
        // model texture is block/snow; red_sandstone is
        // cube_bottom_top).
        "red_sand",
        "ice",
        "white_terracotta",
        "orange_terracotta",
        "magenta_terracotta",
        "light_blue_terracotta",
        "yellow_terracotta",
        "lime_terracotta",
        "pink_terracotta",
        "gray_terracotta",
        "light_gray_terracotta",
        "cyan_terracotta",
        "purple_terracotta",
        "blue_terracotta",
        "brown_terracotta",
        "green_terracotta",
        "red_terracotta",
        "black_terracotta",
        "terracotta",
        "packed_ice",
        "red_sandstone",
        "blue_ice",
        "snow",
        "red_sandstone_top",
        "red_sandstone_bottom",
        // J dappled textures (+ mcmeta where present).
        "coarse_dirt",
        "poplar_sapling",
        "spruce_log",
        "spruce_log_top",
        "poplar_log",
        "poplar_log_top",
        "spruce_leaves",
        "red_poplar_leaves",
        "orange_poplar_leaves",
        "yellow_poplar_leaves",
        "short_grass",
        "red_shrub",
        "brown_mushroom",
        "leaf_litter",
    ];
    if TEXTURES.iter().any(|t| {
        name == format!("assets/minecraft/textures/block/{t}.png")
            || name == format!("assets/minecraft/textures/block/{t}.png.mcmeta")
    }) {
        return true;
    }
    // C7 crack overlay stages destroy_stage_0..9 (OG JAR).
    (0..10)
        .any(|stage| name == format!("assets/minecraft/textures/block/destroy_stage_{stage}.png"))
}

/// Extraction format version; bump when the whitelist grows so
/// old caches re-extract (C7 crack textures, C8 GUI/lang/font,
/// G1 title/select/create sprites, G2 options sprites,
/// G3 survival HUD sprites, G4 inventory/pause,
/// G5 creative inventory, G7 player/sky/shadow/day,
/// G9 water textures/overlay/bucket items, G10 lava/
/// obsidian/fire textures + lava bucket item,
/// H badlands/snow surface blockstates/textures,
/// 16 = H GUI textures slot_highlight/title logo/
/// unknown_server added to whitelist,
/// 17 = fix batch I GUI textures tooltip background/
/// frame, inworld list/separators, leaf_litter item,
/// command_block_side added to whitelist).
pub const EXTRACT_VERSION: u32 = 17;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractReport {
    pub files: usize,
    pub bytes: u64,
    pub jar_sha1: String,
}

/// Marker file recording which verified JAR the extracted tree came
/// from; extraction is skipped only when it matches.
pub fn marker_path(dest_root: &Path) -> PathBuf {
    dest_root.join(".mcrust-client-sha1")
}

pub fn is_extracted(dest_root: &Path, jar_sha1: &str) -> bool {
    fs::read_to_string(marker_path(dest_root))
        .map(|s| s.trim() == format!("v{}:{}", EXTRACT_VERSION, jar_sha1.to_ascii_lowercase()))
        .unwrap_or(false)
}

/// Verify `jar_bytes` against metadata SHA-1/size, then extract the
/// starter-scope entries under `dest_root` (preserving JAR paths).
/// Writes go to a sibling temp tree renamed into place, so an
/// interrupted extraction is never treated as valid.
pub fn extract_client_data(
    jar_bytes: &[u8],
    expected_sha1: &str,
    expected_size: u64,
    dest_root: &Path,
) -> Result<ExtractReport, String> {
    verify_bytes(jar_bytes, expected_sha1, expected_size, "client jar")
        .map_err(|e| e.to_string())?;
    let archive = ZipArchive::parse(jar_bytes)?;
    let tmp_root = dest_root.with_extension("extracting");
    let _ = fs::remove_dir_all(&tmp_root);
    let mut files = 0usize;
    let mut bytes = 0u64;
    for name in archive.entry_names() {
        if !wanted(name) {
            continue;
        }
        // Zip-slip guard: extracted paths must stay under dest_root.
        if name.contains("..") || name.starts_with('/') {
            return Err(format!("unsafe jar entry path: {name}"));
        }
        let data = archive
            .read(name)?
            .ok_or_else(|| format!("jar entry vanished: {name}"))?;
        let dest = tmp_root.join(name);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&dest, &data).map_err(|e| e.to_string())?;
        files += 1;
        bytes += data.len() as u64;
    }
    if files == 0 {
        let _ = fs::remove_dir_all(&tmp_root);
        return Err("client jar contained no starter-scope entries".into());
    }
    fs::write(
        tmp_root.join(".mcrust-client-sha1"),
        format!(
            "v{}:{}",
            EXTRACT_VERSION,
            expected_sha1.to_ascii_lowercase()
        ),
    )
    .map_err(|e| e.to_string())?;
    let _ = fs::remove_dir_all(dest_root);
    fs::rename(&tmp_root, dest_root).map_err(|e| e.to_string())?;
    Ok(ExtractReport {
        files,
        bytes,
        jar_sha1: expected_sha1.to_ascii_lowercase(),
    })
}
