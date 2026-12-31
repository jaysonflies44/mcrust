//! H badlands + surface substitutions: terracotta bands and
//! red sand were material-rule outputs with no block
//! definition, so ChunkTerrainBuilder substituted stone for
//! every band cell (the orange-striped mountain in the
//! 0.11.0 shots was the band pattern rendered in the wrong
//! material). Same root cause for snow_block / ice /
//! packed_ice / blue_ice surface outputs (light-blue patches
//! were packed_ice/ice substituted). OG evidence: Blocks.java
//! (decompiled + bytecode constants), MapColor
//! DYE_TO_TERRACOTTA_COLOR, JAR material_rule/overworld/
//! surface.json (badlands sequence: orange_terracotta cap,
//! terracotta noise bands, minecraft:bandlands, red_sand
//! floor / red_sandstone ceiling, white_terracotta under
//! floor), MaterialSystem.generateClayBands/getBand (192
//! bands), JAR loot tables + blockstate/model JSON.
mod c3b_common;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use c3b_common::overworld;
use mcrust::net::minecraft::client::multiplayer::multi_player_game_mode::starter_drop;
use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::world::item::{creative_mode_tabs, items};
use mcrust::net::minecraft::world::level::block::block::BlockKind;
use mcrust::net::minecraft::world::level::block::blocks;
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::net::minecraft::world::level::material::map_color;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};

const DYED: [(&str, i32, i32, map_color::MapColor); 16] = [
    ("white_terracotta", 541, 578, map_color::TERRACOTTA_WHITE),
    ("orange_terracotta", 542, 579, map_color::TERRACOTTA_ORANGE),
    (
        "magenta_terracotta",
        543,
        580,
        map_color::TERRACOTTA_MAGENTA,
    ),
    (
        "light_blue_terracotta",
        544,
        581,
        map_color::TERRACOTTA_LIGHT_BLUE,
    ),
    ("yellow_terracotta", 545, 582, map_color::TERRACOTTA_YELLOW),
    (
        "lime_terracotta",
        546,
        583,
        map_color::TERRACOTTA_LIGHT_GREEN,
    ),
    ("pink_terracotta", 547, 584, map_color::TERRACOTTA_PINK),
    ("gray_terracotta", 548, 585, map_color::TERRACOTTA_GRAY),
    (
        "light_gray_terracotta",
        549,
        586,
        map_color::TERRACOTTA_LIGHT_GRAY,
    ),
    ("cyan_terracotta", 550, 587, map_color::TERRACOTTA_CYAN),
    ("purple_terracotta", 551, 588, map_color::TERRACOTTA_PURPLE),
    ("blue_terracotta", 552, 589, map_color::TERRACOTTA_BLUE),
    ("brown_terracotta", 553, 590, map_color::TERRACOTTA_BROWN),
    ("green_terracotta", 554, 591, map_color::TERRACOTTA_GREEN),
    ("red_terracotta", 555, 592, map_color::TERRACOTTA_RED),
    ("black_terracotta", 556, 593, map_color::TERRACOTTA_BLACK),
];

#[test]
fn terracotta_family_definitions_exact_og() {
    let registries = BuiltInRegistries::bootstrap();
    // Registry order unchanged: all 1311/1686 names, new
    // definitions occupy their OG ids (not reserved).
    assert_eq!(registries.block.size(), 1311);
    assert_eq!(registries.item.size(), 1686);
    for (name, block_id, item_id, color) in DYED {
        assert!(!registries.block.is_reserved(block_id), "{name} defined");
        let block = registries.block.by_id_value(block_id).unwrap();
        assert_eq!(block.key().identifier().get_path(), name);
        assert_eq!(block.properties().destroy_time, 1.25, "{name}");
        assert_eq!(block.properties().explosion_resistance, 4.2, "{name}");
        assert!(block.properties().requires_correct_tool_for_drops);
        assert_eq!(block.properties().map_color_for_values(&[]), color);
        assert_eq!(
            block
                .properties()
                .block_sound_set
                .as_ref()
                .map(|id| id.get_path()),
            Some("stone"),
            "{name} default sound set"
        );
        assert!(block.get_loot_table().is_some());
        assert!(block.default_block_state().is_solid());
        // Item: registerBlock BlockItem pointing at the block.
        let item = registries.item.by_id_value(item_id).unwrap();
        assert_eq!(item.key().identifier().get_path(), name);
        // Loot self-drop gated by correct tool.
        assert_eq!(starter_drop(block_id, true), Some(item_id), "{name}");
        assert_eq!(starter_drop(block_id, false), None, "{name}");
    }
    // Plain terracotta: COLOR_ORANGE, same strength chain.
    assert_eq!(blocks::TERRACOTTA, 612);
    assert_eq!(items::TERRACOTTA, 613);
    let terracotta = registries.block.by_id_value(blocks::TERRACOTTA).unwrap();
    assert_eq!(
        terracotta.properties().map_color_for_values(&[]),
        map_color::COLOR_ORANGE
    );
    assert_eq!(terracotta.properties().destroy_time, 1.25);
    assert_eq!(
        starter_drop(blocks::TERRACOTTA, true),
        Some(items::TERRACOTTA)
    );
}

#[test]
fn red_sand_red_sandstone_snow_ice_definitions_exact_og() {
    let registries = BuiltInRegistries::bootstrap();
    let check = |id: i32, name: &str| {
        assert!(!registries.block.is_reserved(id), "{name} defined");
        let block = registries.block.by_id_value(id).unwrap();
        assert_eq!(block.key().identifier().get_path(), name);
        block
    };
    // RED_SAND 41 / item 103: SandBlock falling, dust colour.
    assert_eq!((blocks::RED_SAND, items::RED_SAND), (41, 103));
    let red_sand = check(blocks::RED_SAND, "red_sand");
    assert_eq!(red_sand.kind(), BlockKind::FallingSand);
    assert_eq!(red_sand.dust_color(), Some(11098145));
    assert_eq!(red_sand.properties().destroy_time, 0.5);
    assert_eq!(
        red_sand.properties().map_color_for_values(&[]),
        map_color::COLOR_ORANGE
    );
    assert_eq!(starter_drop(blocks::RED_SAND, false), Some(items::RED_SAND));
    // RED_SANDSTONE 658 / item 666.
    assert_eq!((blocks::RED_SANDSTONE, items::RED_SANDSTONE), (658, 666));
    let rss = check(blocks::RED_SANDSTONE, "red_sandstone");
    assert_eq!(rss.properties().destroy_time, 0.8);
    assert!(rss.properties().requires_correct_tool_for_drops);
    assert_eq!(
        starter_drop(blocks::RED_SANDSTONE, true),
        Some(items::RED_SANDSTONE)
    );
    assert_eq!(starter_drop(blocks::RED_SANDSTONE, false), None);
    // SNOW_BLOCK 327 / item 424.
    assert_eq!((blocks::SNOW_BLOCK, items::SNOW_BLOCK), (327, 424));
    let snow = check(blocks::SNOW_BLOCK, "snow_block");
    assert_eq!(snow.properties().destroy_time, 0.2);
    assert!(snow.properties().requires_correct_tool_for_drops);
    assert_eq!(snow.properties().map_color_for_values(&[]), map_color::SNOW);
    assert_eq!(
        snow.properties()
            .block_sound_set
            .as_ref()
            .map(|id| id.get_path()),
        Some("snow")
    );
    // ICE 326 / item 423: friction, random ticks, no occlusion.
    assert_eq!((blocks::ICE, items::ICE), (326, 423));
    let ice = check(blocks::ICE, "ice");
    assert_eq!(ice.properties().friction, 0.98);
    assert_eq!(ice.properties().destroy_time, 0.5);
    assert!(ice.properties().is_randomly_ticking);
    assert!(!ice.properties().can_occlude);
    assert!(!ice.default_block_state().is_solid_render());
    // PACKED_ICE 614 / item 614, BLUE_ICE 889 / item 808.
    assert_eq!((blocks::PACKED_ICE, items::PACKED_ICE), (614, 614));
    let packed = check(blocks::PACKED_ICE, "packed_ice");
    assert_eq!(packed.properties().friction, 0.98);
    assert_eq!(packed.properties().destroy_time, 0.5);
    assert!(packed.default_block_state().is_solid_render());
    assert_eq!((blocks::BLUE_ICE, items::BLUE_ICE), (889, 808));
    let blue = check(blocks::BLUE_ICE, "blue_ice");
    assert_eq!(blue.properties().friction, 0.989);
    assert_eq!(blue.properties().destroy_time, 2.8);
    // Ice family loot is silk-touch only: no by-hand drop.
    for id in [blocks::ICE, blocks::PACKED_ICE, blocks::BLUE_ICE] {
        assert_eq!(starter_drop(id, true), None);
        assert_eq!(starter_drop(id, false), None);
    }
}

#[test]
fn creative_tab_placement_og_order() {
    let tabs = creative_mode_tabs::all_tabs();
    let colored = tabs[creative_mode_tabs::COLORED_BLOCKS].display_items;
    // TERRACOTTA then DYED in gameplayColorOrder, then GLASS.
    assert_eq!(colored[0], items::TERRACOTTA);
    assert_eq!(colored[1], items::WHITE_TERRACOTTA);
    assert_eq!(colored[2], items::LIGHT_GRAY_TERRACOTTA);
    assert_eq!(colored[16], items::PINK_TERRACOTTA);
    assert_eq!(colored[17], items::GLASS);
    let natural = tabs[creative_mode_tabs::NATURAL_BLOCKS].display_items;
    let at = |id: i32| natural.iter().position(|i| *i == id).unwrap();
    assert!(at(items::SAND) < at(items::RED_SAND));
    assert!(at(items::RED_SAND) < at(items::RED_SANDSTONE));
    assert!(at(items::RED_SANDSTONE) < at(items::ICE));
    assert!(at(items::ICE) < at(items::PACKED_ICE));
    assert!(at(items::PACKED_ICE) < at(items::BLUE_ICE));
    assert!(at(items::BLUE_ICE) < at(items::SNOW_BLOCK));
    assert!(at(items::SNOW_BLOCK) < at(items::STONE));
    let building = tabs[creative_mode_tabs::BUILDING_BLOCKS].display_items;
    let bat = |id: i32| building.iter().position(|i| *i == id).unwrap();
    assert!(bat(items::COBBLESTONE) < bat(items::RED_SANDSTONE));
    assert!(bat(items::RED_SANDSTONE) < bat(items::PACKED_ICE));
    assert!(bat(items::PACKED_ICE) < bat(items::SNOW_BLOCK));
}

#[test]
fn clay_band_sequence_fixture_seed42() {
    // MaterialSystem.generateClayBands: 192 bands from
    // fromHashOf("minecraft:clay_bands"); only the OG band
    // colours, base terracotta dominant.
    let world = overworld(42);
    let system = world.random_state.material_system();
    assert_eq!(system.clay_bands.len(), 192);
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for band in &system.clay_bands {
        *counts.entry(band.block.get_path().to_string()).or_default() += 1;
    }
    println!("clay band counts seed42: {counts:?}");
    for name in counts.keys() {
        assert!(
            matches!(
                name.as_str(),
                "terracotta"
                    | "orange_terracotta"
                    | "yellow_terracotta"
                    | "brown_terracotta"
                    | "red_terracotta"
                    | "white_terracotta"
                    | "light_gray_terracotta"
            ),
            "non-OG band colour {name}"
        );
    }
    // Exact seed-42 fixture (192 bands).
    assert_eq!(counts["terracotta"], 81);
    assert_eq!(counts["orange_terracotta"], 48);
    assert_eq!(counts["brown_terracotta"], 23);
    assert_eq!(counts["red_terracotta"], 13);
    assert_eq!(counts["white_terracotta"], 11);
    assert_eq!(counts["light_gray_terracotta"], 10);
    assert_eq!(counts["yellow_terracotta"], 6);
    // getBand(x, y, z): index = (y + round(offsetNoise*4)
    // + 192) mod 192 — consecutive y walks the band array
    // consecutively (wrapping), never a dirt/stone substitute.
    let seq: Vec<String> = (60..60 + 192)
        .map(|y| {
            system
                .get_band(-3084, y, -3200)
                .block
                .get_path()
                .to_string()
        })
        .collect();
    let mut seq_counts: BTreeMap<String, usize> = BTreeMap::new();
    for name in &seq {
        *seq_counts.entry(name.clone()).or_default() += 1;
    }
    assert_eq!(seq_counts, counts, "full y-period = band array");
}

#[test]
fn badlands_chunk_places_bands_and_red_sand_no_substitution() {
    // Seed-search (noise biome grid, quart y=20): badlands
    // at block (-3084,-3200) -> chunk (-193,-200);
    // eroded_badlands (-2464,-3200) -> chunk (-154,-200).
    let world = overworld(42);
    for (chunk_pos, min_red_sand) in [
        (ChunkPos::new(-193, -200), 1),
        (ChunkPos::new(-154, -200), 100),
    ] {
        let (chunk, report) = world.generate_full(chunk_pos);
        let placed = &report.fill.placed_histogram;
        let get = |name: &str| placed.get(name).copied().unwrap_or(0);
        assert!(
            get("minecraft:terracotta") > 1000,
            "{chunk_pos:?} {placed:?}"
        );
        assert!(get("minecraft:orange_terracotta") > 500);
        assert!(get("minecraft:white_terracotta") > 100);
        assert!(get("minecraft:brown_terracotta") > 100);
        assert!(get("minecraft:light_gray_terracotta") > 10);
        assert!(
            get("minecraft:red_sand") >= min_red_sand,
            "{chunk_pos:?} red_sand {}",
            get("minecraft:red_sand")
        );
        // No band/red-sand output is substituted any more,
        // and no dirt bands are placed by the surface rule.
        for name in [
            "minecraft:terracotta",
            "minecraft:orange_terracotta",
            "minecraft:white_terracotta",
            "minecraft:brown_terracotta",
            "minecraft:light_gray_terracotta",
            "minecraft:yellow_terracotta",
            "minecraft:red_terracotta",
            "minecraft:red_sand",
            "minecraft:red_sandstone",
        ] {
            assert!(
                !report.fill.substituted.contains_key(name),
                "{name} still substituted in {chunk_pos:?}"
            );
        }
        assert!(
            get("minecraft:dirt") <= 2,
            "dirt bands in {chunk_pos:?}: {}",
            get("minecraft:dirt")
        );
        // Actual chunk cells carry the band block ids.
        let mut cells: BTreeMap<i32, usize> = BTreeMap::new();
        for x in 0..16 {
            for z in 0..16 {
                for y in 40..160 {
                    let id = chunk
                        .get_block_state_xyz(
                            chunk_pos.get_min_block_x() + x,
                            y,
                            chunk_pos.get_min_block_z() + z,
                        )
                        .get_block_id();
                    *cells.entry(id).or_default() += 1;
                }
            }
        }
        assert!(cells[&blocks::TERRACOTTA] > 500, "{chunk_pos:?} cells");
        assert!(cells[&blocks::ORANGE_TERRACOTTA] > 200);
        assert!(cells[&blocks::RED_SAND] >= min_red_sand);
        println!(
            "badlands {chunk_pos:?} substituted {:?}",
            report.fill.substituted
        );
    }
}

#[test]
fn frozen_peaks_chunk_places_snow_and_packed_ice() {
    // Seed-search: frozen_peaks block (760,-820) -> chunk
    // (47,-52); snowy_slopes (636,-796) -> chunk (39,-50).
    let world = overworld(42);
    let (_chunk, report) = world.generate_full(ChunkPos::new(47, -52));
    let placed = &report.fill.placed_histogram;
    assert!(
        placed.get("minecraft:snow_block").copied().unwrap_or(0) > 100,
        "{placed:?}"
    );
    assert!(
        placed.get("minecraft:packed_ice").copied().unwrap_or(0) > 10,
        "{placed:?}"
    );
    for name in [
        "minecraft:snow_block",
        "minecraft:packed_ice",
        "minecraft:ice",
        "minecraft:blue_ice",
    ] {
        assert!(
            !report.fill.substituted.contains_key(name),
            "{name} still substituted"
        );
    }
    let (_chunk, report) = world.generate_full(ChunkPos::new(39, -50));
    assert!(
        report
            .fill
            .placed_histogram
            .get("minecraft:snow_block")
            .copied()
            .unwrap_or(0)
            > 100
    );
}

#[test]
fn extraction_and_model_resolution_for_new_blocks() {
    for name in [
        "terracotta",
        "orange_terracotta",
        "red_sand",
        "red_sandstone",
        "snow_block",
        "ice",
        "packed_ice",
        "blue_ice",
    ] {
        assert!(STARTER_BLOCKS.contains(&name), "{name} extracted");
    }
    let jar = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("research/original/client.jar");
    if !jar.exists() {
        eprintln!("skipping: research client.jar absent");
        return;
    }
    let jar_bytes = std::fs::read(&jar).unwrap();
    let dest = std::env::temp_dir().join(format!("mcrust-h-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dest);
    extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    // Blockstate + texture for every new block extracted.
    for name in STARTER_BLOCKS {
        if name == "air" || name == "water" || name == "lava" {
            continue;
        }
        assert!(
            dest.join(format!("assets/minecraft/blockstates/{name}.json"))
                .exists(),
            "blockstate {name}"
        );
    }
    for tex in [
        "terracotta",
        "orange_terracotta",
        "red_sand",
        "red_sandstone",
        "red_sandstone_top",
        "red_sandstone_bottom",
        "snow",
        "ice",
        "packed_ice",
        "blue_ice",
    ] {
        assert!(
            dest.join(format!("assets/minecraft/textures/block/{tex}.png"))
                .exists(),
            "texture {tex}"
        );
    }
    // Meshing model resolution: every starter block resolves
    // a model; new cube_all / cube_bottom_top textures appear.
    let read = |rel: &str| std::fs::read_to_string(dest.join(rel)).ok();
    let models = BlockStateModelSet::from_sources(
        &STARTER_BLOCKS,
        &|b| read(&format!("assets/minecraft/blockstates/{b}.json")),
        &|m| read(&format!("assets/minecraft/models/{m}.json")),
    )
    .unwrap();
    let textures = models.texture_names();
    println!("model textures {}: {textures:?}", textures.len());
    for tex in [
        "block/terracotta",
        "block/orange_terracotta",
        "block/red_sand",
        "block/red_sandstone_top",
        "block/snow",
        "block/ice",
        "block/packed_ice",
        "block/blue_ice",
    ] {
        assert!(textures.iter().any(|t| t == tex), "texture {tex}");
    }
    let _ = Rc::new(());
}
