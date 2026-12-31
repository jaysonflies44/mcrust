//! J dappled_forest: Jayson's orange biome. OG evidence
//! (26.4.1 JAR): biome JSON temp/downfall 0.6/0.6, effects
//! grass #df6827 / foliage #e68e30 / dry_foliage #8c3a04 /
//! water #375154, sky #7ca3ff, fog #ccd8e2; surface rule
//! coarse_dirt patches (small_patch noise) else grass_block
//! — the orange terrain is the grass tint, not substituted
//! orange blocks (the defect was coarse_dirt undefined ->
//! stone patches, plus missing poplar trees/vegetation).
//! Trees: trees_dappled_forest weighted selector red poplar
//! 200 / orange 240 / yellow 90 / spruce 27 / fallen poplar
//! 120. Deferred+counted: glow_lichen, shelf_mushroom
//! decorator/block, attached brown_mushroom on fallen logs.
mod c3b_common;

use std::path::PathBuf;

use c3b_common::overworld;
use mcrust::net::minecraft::client::multiplayer::multi_player_game_mode::starter_drop;
use mcrust::net::minecraft::client::renderer::biome_colors::{
    block_constant_tint, block_tint_kind, TintKind,
};
use mcrust::net::minecraft::client::renderer::block::block_state_model_set::BlockStateModelSet;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::world::item::{creative_mode_tabs, items};
use mcrust::net::minecraft::world::level::biome::biome::load_biomes;
use mcrust::net::minecraft::world::level::block::blocks;
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::platform::assets::{AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE};
use mcrust::platform::client_data::{extract_client_data, STARTER_BLOCKS};

const NEW: [(&str, i32, i32); 12] = [
    ("coarse_dirt", blocks::COARSE_DIRT, items::COARSE_DIRT),
    (
        "poplar_sapling",
        blocks::POPLAR_SAPLING,
        items::POPLAR_SAPLING,
    ),
    ("spruce_log", blocks::SPRUCE_LOG, items::SPRUCE_LOG),
    ("poplar_log", blocks::POPLAR_LOG, items::POPLAR_LOG),
    ("spruce_leaves", blocks::SPRUCE_LEAVES, items::SPRUCE_LEAVES),
    (
        "red_poplar_leaves",
        blocks::RED_POPLAR_LEAVES,
        items::RED_POPLAR_LEAVES,
    ),
    (
        "orange_poplar_leaves",
        blocks::ORANGE_POPLAR_LEAVES,
        items::ORANGE_POPLAR_LEAVES,
    ),
    (
        "yellow_poplar_leaves",
        blocks::YELLOW_POPLAR_LEAVES,
        items::YELLOW_POPLAR_LEAVES,
    ),
    ("short_grass", blocks::SHORT_GRASS, items::SHORT_GRASS),
    ("red_shrub", blocks::RED_SHRUB, items::RED_SHRUB),
    (
        "brown_mushroom",
        blocks::BROWN_MUSHROOM,
        items::BROWN_MUSHROOM,
    ),
    ("leaf_litter", blocks::LEAF_LITTER, items::LEAF_LITTER),
];

#[test]
fn dappled_block_definitions_exact_ids() {
    let registries = BuiltInRegistries::bootstrap();
    assert_eq!(registries.block.size(), 1311);
    assert_eq!(registries.item.size(), 1686);
    // OG registry ids (Blocks.java order).
    assert_eq!(
        NEW.map(|(_, b, i)| (b, i)),
        [
            (10, 68),
            (35, 98),
            (52, 176),
            (60, 184),
            (95, 228),
            (103, 236),
            (104, 237),
            (105, 238),
            (140, 250),
            (144, 253),
            (215, 329),
            (1258, 343),
        ]
    );
    for (name, block_id, item_id) in NEW {
        assert!(!registries.block.is_reserved(block_id), "{name} defined");
        let block = registries.block.by_id_value(block_id).unwrap();
        assert_eq!(block.key().identifier().get_path(), name);
        let item = registries.item.by_id_value(item_id).unwrap();
        assert_eq!(item.key().identifier().get_path(), name);
        assert!(STARTER_BLOCKS.contains(&name), "{name} extracted");
    }
    // Self-drops; leaves/short_grass chance drops deferred.
    for id in [
        blocks::COARSE_DIRT,
        blocks::POPLAR_SAPLING,
        blocks::SPRUCE_LOG,
        blocks::POPLAR_LOG,
        blocks::RED_SHRUB,
        blocks::BROWN_MUSHROOM,
        blocks::LEAF_LITTER,
    ] {
        assert!(starter_drop(id, false).is_some(), "drop {id}");
    }
    for id in [
        blocks::SPRUCE_LEAVES,
        blocks::RED_POPLAR_LEAVES,
        blocks::SHORT_GRASS,
    ] {
        assert_eq!(starter_drop(id, false), None, "deferred drop {id}");
    }
    // OG BlockColors tint sources.
    assert_eq!(block_tint_kind(blocks::GRASS_BLOCK), Some(TintKind::Grass));
    assert_eq!(block_tint_kind(blocks::SHORT_GRASS), Some(TintKind::Grass));
    assert_eq!(block_tint_kind(blocks::OAK_LEAVES), Some(TintKind::Foliage));
    assert_eq!(
        block_tint_kind(blocks::LEAF_LITTER),
        Some(TintKind::DryFoliage)
    );
    assert_eq!(block_tint_kind(blocks::RED_POPLAR_LEAVES), None);
    assert_eq!(block_tint_kind(blocks::RED_SHRUB), None);
    assert!(block_constant_tint(blocks::SPRUCE_LEAVES).is_some());
}

#[test]
fn dappled_biome_json_values_and_tint_overrides() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("research/data_c3a/data/minecraft/worldgen/biome");
    let biomes =
        load_biomes(&|name| std::fs::read_to_string(root.join(format!("{name}.json"))).ok())
            .unwrap();
    assert_eq!(biomes.len(), 68, "overworld 57 + nether 5 + end 5 + void");
    let dappled = &biomes[11];
    assert_eq!(dappled.name, "dappled_forest");
    assert_eq!(dappled.temperature, 0.6);
    assert_eq!(dappled.downfall, 0.6);
    assert!(dappled.has_precipitation);
    // Overrides win over any colormap sample.
    assert_eq!(dappled.get_grass_color(0.0, 0.0, 0) & 0xFFFFFF, 0xDF6827);
    assert_eq!(dappled.get_foliage_color(0) & 0xFFFFFF, 0xE68E30);
    assert_eq!(dappled.get_dry_foliage_color(0) & 0xFFFFFF, 0x8C3A04);
    assert_eq!(dappled.get_water_color() & 0xFFFFFF, 0x375154);
    assert_eq!(dappled.sky_color.map(|c| c & 0xFFFFFF), Some(0x7CA3FF));
    assert_eq!(dappled.fog_color.map(|c| c & 0xFFFFFF), Some(0xCCD8E2));
    assert_eq!(
        dappled.water_fog_color.map(|c| c & 0xFFFFFF),
        Some(0x375154)
    );
    assert_eq!(
        dappled.generation.carvers,
        [
            "minecraft:cave",
            "minecraft:cave_extra_underground",
            "minecraft:canyon"
        ]
    );
    assert_eq!(dappled.generation.features.len(), 11);
    assert_eq!(
        dappled.generation.features[9],
        [
            "minecraft:glow_lichen",
            "minecraft:trees_dappled_forest",
            "minecraft:brown_mushroom_dappled_forest",
            "minecraft:patch_red_shrub",
            "minecraft:patch_grass_forest",
        ]
    );
    // ice_caves / sulfur_caves present with own overrides.
    let ice = biomes.iter().find(|b| b.name == "ice_caves").unwrap();
    assert_eq!(ice.get_water_color() & 0xFFFFFF, 0x14559B);
    let sulfur = biomes.iter().find(|b| b.name == "sulfur_caves").unwrap();
    assert_eq!(sulfur.get_grass_color(0.0, 0.0, 0) & 0xFFFFFF, 0xABA64F);
    assert_eq!(sulfur.get_water_color() & 0xFFFFFF, 0x34BF89);
}

#[test]
fn dappled_creative_tab_order() {
    let tabs = creative_mode_tabs::all_tabs();
    let natural = tabs[creative_mode_tabs::NATURAL_BLOCKS].display_items;
    let at = |id: i32| natural.iter().position(|i| *i == id).unwrap();
    assert!(at(items::DIRT) < at(items::COARSE_DIRT));
    assert!(at(items::OAK_LOG) < at(items::SPRUCE_LOG));
    assert!(at(items::SPRUCE_LOG) < at(items::POPLAR_LOG));
    assert!(at(items::POPLAR_LOG) < at(items::OAK_LEAVES));
    assert!(at(items::OAK_LEAVES) < at(items::SPRUCE_LEAVES));
    assert!(at(items::SPRUCE_LEAVES) < at(items::RED_POPLAR_LEAVES));
    assert!(at(items::RED_POPLAR_LEAVES) < at(items::ORANGE_POPLAR_LEAVES));
    assert!(at(items::ORANGE_POPLAR_LEAVES) < at(items::YELLOW_POPLAR_LEAVES));
    assert!(at(items::YELLOW_POPLAR_LEAVES) < at(items::POPLAR_SAPLING));
    assert!(at(items::POPLAR_SAPLING) < at(items::BROWN_MUSHROOM));
    assert!(at(items::BROWN_MUSHROOM) < at(items::SHORT_GRASS));
    assert!(at(items::SHORT_GRASS) < at(items::RED_SHRUB));
    assert!(at(items::RED_SHRUB) < at(items::LEAF_LITTER));
    assert!(at(items::LEAF_LITTER) < at(items::BEDROCK));
}

#[test]
fn dappled_chunk_surface_and_vegetation_seed42() {
    // Seed-search (noise biome grid quart y=20): dappled
    // chunk (89,3) land, (90,2) with brown mushrooms.
    let world = overworld(42);
    let (_chunk, report) = world.generate_full(ChunkPos::new(89, 3));
    let fill = &report.fill.placed_histogram;
    assert_eq!(fill.get("minecraft:grass_block"), Some(&207));
    assert_eq!(fill.get("minecraft:coarse_dirt"), Some(&49));
    assert!(
        !report
            .fill
            .substituted
            .contains_key("minecraft:coarse_dirt"),
        "coarse_dirt no longer substituted: {:?}",
        report.fill.substituted
    );
    let placed = &report.decoration.blocks_placed;
    assert_eq!(placed.get("poplar_log"), Some(&35));
    assert_eq!(placed.get("yellow_poplar_leaves"), Some(&434));
    assert_eq!(placed.get("leaf_litter"), Some(&49));
    // I3 canSurvive: 5 of the old 7 red_shrub floated
    // (air-only placement); OG ground check leaves 2.
    assert_eq!(placed.get("red_shrub"), Some(&2));
    // I3 canSurvive likewise: 19 of the old 23 short_grass
    // floated (canopy/leaf-litter origins); OG
    // #supports_vegetation ground check leaves 4.
    assert_eq!(placed.get("short_grass"), Some(&4));
    // Deferred, counted — never silent.
    assert_eq!(
        report.decoration.omitted.get("minecraft:glow_lichen"),
        Some(&38)
    );
    assert_eq!(
        report
            .decoration
            .omitted
            .get("minecraft:shelf_mushroom_decorator"),
        Some(&4)
    );
    let (_chunk, report) = world.generate_full(ChunkPos::new(90, 2));
    let placed = &report.decoration.blocks_placed;
    assert_eq!(placed.get("red_poplar_leaves"), Some(&224));
    // I3 canSurvive (MushroomBlock sturdy-centre): both old
    // brown_mushroom origins lacked a sturdy UP face below.
    assert_eq!(placed.get("brown_mushroom"), None);
    assert_eq!(placed.get("leaf_litter"), Some(&11));
}

#[test]
fn dappled_models_resolve_including_multipart_leaf_litter() {
    let jar = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("research/original/client.jar");
    if !jar.exists() {
        eprintln!("skipping: research client.jar absent");
        return;
    }
    let jar_bytes = std::fs::read(&jar).unwrap();
    let dest = std::env::temp_dir().join(format!("mcrust-j-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dest);
    extract_client_data(&jar_bytes, AUDITED_CLIENT_SHA1, AUDITED_CLIENT_SIZE, &dest).unwrap();
    for tex in [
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
    ] {
        assert!(
            dest.join(format!("assets/minecraft/textures/block/{tex}.png"))
                .exists(),
            "texture {tex}"
        );
    }
    assert!(dest
        .join("assets/minecraft/textures/colormap/dry_foliage.png")
        .exists());
    let read = |rel: &str| std::fs::read_to_string(dest.join(rel)).ok();
    let models = BlockStateModelSet::from_sources(
        &STARTER_BLOCKS,
        &|b| read(&format!("assets/minecraft/blockstates/{b}.json")),
        &|m| read(&format!("assets/minecraft/models/{m}.json")),
    )
    .unwrap();
    // Multipart expansion: segment 3 stacks two models.
    let seg3 = models.get("leaf_litter", "facing=north,segment_amount=3");
    assert!(
        seg3.is_some(),
        "leaf_litter multipart keys: {:?}",
        models.variant_keys("leaf_litter")
    );
    let seg1 = models
        .get("leaf_litter", "facing=north,segment_amount=1")
        .unwrap();
    assert!(
        seg3.unwrap()[0].model.elements.len() > seg1[0].model.elements.len(),
        "segment 3 stacks leaf_litter_2 + leaf_litter_3"
    );
    let textures = models.texture_names();
    for tex in ["block/leaf_litter", "block/red_shrub", "block/short_grass"] {
        assert!(textures.iter().any(|t| t == tex), "texture {tex}");
    }
}
