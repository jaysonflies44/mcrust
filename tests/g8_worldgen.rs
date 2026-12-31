//! G8 worldgen tests: carvers, features, determinism
//! (chunk alone == chunk in grid, blocks + biomes), feature
//! sorter shape, surface variation, save biome round-trip.
mod c3b_common;

use c3b_common::{chunk_hash, overworld};
use mcrust::net::minecraft::world::level::biome::biomes;
use mcrust::net::minecraft::world::level::chunk::level_chunk::LevelChunk;
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;

fn biome_hash(chunk: &LevelChunk) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    let pos = chunk.get_pos();
    for x in 0..16 {
        for z in 0..16 {
            for y in -64..320 {
                let biome = chunk.access().get_biome(
                    pos.get_min_block_x() + x,
                    y,
                    pos.get_min_block_z() + z,
                );
                hash ^= biome as u64;
                hash = hash.wrapping_mul(0x100000001b3);
            }
        }
    }
    hash
}

#[test]
fn chunk_alone_equals_chunk_in_grid_blocks_and_biomes() {
    let world = overworld(42);
    let target = ChunkPos::new(-2, 0);
    let (alone, alone_report) = world.generate_full(target);
    let alone_hash = chunk_hash(&alone, &world.registries);
    let alone_biomes = biome_hash(&alone);
    // Generate the 3x3 neighbourhood first (different order),
    // then the target again: identical blocks, biomes, counts.
    for dz in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dz == 0 {
                continue;
            }
            let _ = world.generate(ChunkPos::new(target.x() + dx, target.z() + dz));
        }
    }
    let (in_grid, grid_report) = world.generate_full(target);
    assert_eq!(chunk_hash(&in_grid, &world.registries), alone_hash);
    assert_eq!(biome_hash(&in_grid), alone_biomes);
    assert_eq!(
        alone_report.decoration.blocks_placed,
        grid_report.decoration.blocks_placed
    );
    assert_eq!(
        alone_report.fill.carved_cells,
        grid_report.fill.carved_cells
    );
}

#[test]
fn cave_and_tree_presence_seed42() {
    let world = overworld(42);
    let (chunk, report) = world.generate_full(ChunkPos::new(-2, 0));
    assert!(report.fill.carved_cells > 1000, "carving mask cells");
    assert!(report.fill.carved_air > 0, "carved air placed");
    let logs = report
        .decoration
        .blocks_placed
        .get("oak_log")
        .copied()
        .unwrap_or(0);
    let leaves = report
        .decoration
        .blocks_placed
        .get("oak_leaves")
        .copied()
        .unwrap_or(0);
    assert!(logs >= 4, "oak trunks placed: {logs}");
    assert!(leaves >= 20, "oak leaves placed: {leaves}");
    // Count actual log blocks in the chunk.
    let mut log_blocks = 0;
    for x in 0..16 {
        for z in 0..16 {
            for y in -64..320 {
                if chunk.get_block_state_xyz(x, y, z).get_block_id() == 51 {
                    log_blocks += 1;
                }
            }
        }
    }
    assert_eq!(log_blocks, logs);
    // Biome palette is real (not fixed plains).
    let mut palette = Vec::new();
    chunk.access().collect_biomes_in_palette(&mut palette);
    let names: Vec<_> = palette
        .iter()
        .map(|id| biomes::name_of(*id).unwrap_or("?"))
        .collect();
    assert!(names.contains(&"dark_forest"), "palette {names:?}");
    assert!(names.contains(&"lush_caves"), "underground biome {names:?}");
}

#[test]
fn ore_substitution_counted_by_og_id() {
    let world = overworld(42);
    let (_chunk, report) = world.generate_full(ChunkPos::new(0, 0));
    for ore in [
        "minecraft:coal_ore",
        "minecraft:iron_ore",
        "minecraft:copper_ore",
    ] {
        assert!(
            report.decoration.substituted.get(ore).copied().unwrap_or(0) > 0,
            "{ore} substituted+counted"
        );
    }
    // G9: spring_water places real water (not omitted).
    // G10: spring_lava_overworld/lake_lava place real
    // lava (not omitted); attempts recorded.
    for id in [
        "minecraft:spring_lava_overworld",
        "minecraft:spring_lava_frozen",
        "minecraft:lake_lava",
    ] {
        assert!(
            !report.decoration.omitted.contains_key(id),
            "{id} still omitted"
        );
    }
    assert_eq!(
        report
            .decoration
            .attempts
            .get("minecraft:spring_lava_overworld")
            .copied()
            .unwrap_or(0),
        20
    );
}

#[test]
fn feature_sorter_shape() {
    let world = overworld(42);
    let steps = world.generator.features_per_step();
    assert_eq!(steps.len(), 11);
    let counts: Vec<usize> = steps.iter().map(|s| s.features.len()).collect();
    assert_eq!(counts, vec![0, 4, 6, 4, 4, 0, 55, 11, 3, 109, 1]);
    assert_eq!(counts.iter().sum::<usize>(), 197);
    // Every sorted feature exists in the placed-feature data and
    // index_mapping is consistent.
    for step in steps {
        for (index, feature) in step.features.iter().enumerate() {
            assert_eq!(step.index_mapping[feature], index);
        }
    }
}

#[test]
fn desert_surface_is_sand() {
    // Seed-search result (tests/g8_probe search_biomes):
    // desert at block (-1632, -1632), chunk (-102, -102).
    let world = overworld(42);
    let (chunk, report) = world.generate_full(ChunkPos::new(-102, -102));
    let sand = report
        .fill
        .placed_histogram
        .get("minecraft:sand")
        .copied()
        .unwrap_or(0);
    assert!(sand > 100, "desert sand surface: {sand}");
    let biome = chunk.access().get_biome(-1632 + 8, 80, -1632 + 8);
    println!("desert chunk biome at y80: {:?}", biomes::name_of(biome));
}

#[test]
fn snowy_surface_freeze_attempts() {
    // Seed-search result: snowy_plains at block (4816, 768),
    // chunk (301, 48).
    let world = overworld(42);
    let (chunk, report) = world.generate_full(ChunkPos::new(301, 48));
    let biome = chunk.access().get_biome(4816 + 8, 80, 768 + 8);
    println!("snowy chunk biome at y80: {:?}", biomes::name_of(biome));
    assert_eq!(
        report
            .decoration
            .attempts
            .get("minecraft:freeze_top_layer")
            .copied()
            .unwrap_or(0),
        1
    );
}

#[test]
fn biome_palette_save_compat() {
    use mcrust::net::minecraft::nbt::compound_tag::CompoundTag;
    use mcrust::net::minecraft::nbt::list_tag::ListTag;
    use mcrust::net::minecraft::nbt::string_tag::StringTag;
    use mcrust::net::minecraft::nbt::tag::Tag;
    use mcrust::platform::save::chunk_from_tag;

    let world = overworld(42);
    let make_tag = |biome_name: &str| {
        let mut block_palette = ListTag::new();
        block_palette.add(Tag::String(StringTag::value_of(
            "minecraft:air".to_string(),
        )));
        let mut block_states = CompoundTag::new();
        block_states.put_list("palette", block_palette);
        let mut biome_palette = ListTag::new();
        biome_palette.add(Tag::String(StringTag::value_of(biome_name.to_string())));
        let mut biomes_tag = CompoundTag::new();
        biomes_tag.put_list("palette", biome_palette);
        let mut section = CompoundTag::new();
        section.put_compound("block_states", block_states);
        section.put_compound("biomes", biomes_tag);
        section.put_byte("Y", 4);
        let mut sections = ListTag::new();
        sections.add(Tag::Compound(section));
        let mut tag = CompoundTag::new();
        tag.put_int("xPos", 0);
        tag.put_int("zPos", 0);
        tag.put_list("sections", sections);
        tag
    };
    // Pre-G8 save: single plains palette, no data.
    let chunk = chunk_from_tag(
        &make_tag("minecraft:plains"),
        &world.registries,
        world.height_accessor(),
    )
    .expect("old plains save loads");
    assert_eq!(
        chunk.access().get_biome(8, 72, 8),
        biomes::id_of("plains").unwrap()
    );
    // G8 save: real biome palette.
    let chunk = chunk_from_tag(
        &make_tag("minecraft:desert"),
        &world.registries,
        world.height_accessor(),
    )
    .expect("desert save loads");
    assert_eq!(
        chunk.access().get_biome(8, 72, 8),
        biomes::id_of("desert").unwrap()
    );
    // Unknown biome is a clear error, never substituted.
    assert!(chunk_from_tag(
        &make_tag("minecraft:not_a_biome"),
        &world.registries,
        world.height_accessor()
    )
    .is_err());
}
