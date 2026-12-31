//! C3b terrain fill tests: determinism, bedrock gradient, surface
//! histogram, heightmap consistency, fluid omission decision.
//! Transcription tests against OG data/code traced 2026-12-30; no
//! Java oracle claim.

mod c3b_common;

use std::time::Instant;

use c3b_common::{chunk_hash, overworld};
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::net::minecraft::world::level::levelgen::heightmap::Types;

const BEDROCK_ID: i32 = 36;
const GRASS_BLOCK_ID: i32 = 8;

#[test]
fn same_seed_reproducible_different_seed_differs() {
    let world_a = overworld(42);
    let (chunk_a, _) = world_a.generate(ChunkPos::new(0, 0));
    let world_b = overworld(42);
    let (chunk_b, _) = world_b.generate(ChunkPos::new(0, 0));
    assert_eq!(
        chunk_hash(&chunk_a, &world_a.registries),
        chunk_hash(&chunk_b, &world_b.registries)
    );
    let world_c = overworld(43);
    let (chunk_c, _) = world_c.generate(ChunkPos::new(0, 0));
    assert_ne!(
        chunk_hash(&chunk_a, &world_a.registries),
        chunk_hash(&chunk_c, &world_c.registries)
    );
}

#[test]
fn chunk_alone_equals_chunk_in_grid() {
    let world = overworld(42);
    let (alone, _) = world.generate(ChunkPos::new(3, -2));
    let alone_hash = chunk_hash(&alone, &world.registries);
    let mut grid_hash = 0;
    for cx in 2..=4 {
        for cz in -3..=-1 {
            let (chunk, _) = world.generate(ChunkPos::new(cx, cz));
            if cx == 3 && cz == -2 {
                grid_hash = chunk_hash(&chunk, &world.registries);
            }
        }
    }
    assert_eq!(alone_hash, grid_hash);
}

#[test]
fn bedrock_floor_gradient() {
    // OG bedrock_floor: vertical gradient true at/below above_bottom
    // 0 (y=-64), false at/above above_bottom 5 (y=-59).
    let world = overworld(42);
    let (chunk, _) = world.generate(ChunkPos::new(-2, 0));
    let bedrock_at = |y: i32| -> usize {
        let mut count = 0;
        for x in 0..16 {
            for z in 0..16 {
                if chunk.get_block_state_xyz(-32 + x, y, z).get_block_id() == BEDROCK_ID {
                    count += 1;
                }
            }
        }
        count
    };
    assert_eq!(bedrock_at(-64), 256, "bottom layer all bedrock");
    let counts: Vec<usize> = (-63..=-60).map(bedrock_at).collect();
    for pair in counts.windows(2) {
        assert!(pair[0] > pair[1], "bedrock counts decrease: {counts:?}");
    }
    assert!(counts.iter().all(|&count| count > 0 && count < 256));
    assert_eq!(bedrock_at(-59), 0);
    assert_eq!(bedrock_at(-58), 0);
}

#[test]
fn land_surface_histogram_and_top_block() {
    // Seed 42 chunk (-2,0): dark_forest surface (G8 real biome)
    // produces grass over dirt over stone; deepslate underground
    // is substituted+counted; carvers remove part of the fill.
    let world = overworld(42);
    let (chunk, report) = world.generate(ChunkPos::new(-2, 0));
    assert_eq!(report.og_histogram["minecraft:grass_block"], 236);
    assert_eq!(report.placed_histogram["minecraft:grass_block"], 236);
    assert_eq!(report.placed_histogram["minecraft:dirt"], 1031);
    assert_eq!(report.substituted["minecraft:deepslate"], 16677);
    assert!(report.carved_cells > 0, "cave/canyon carving present");
    assert!(report.carved_air > 0);
    // G9: water placed real, no longer omitted.
    assert_eq!(
        report.water_placed, 492,
        "water placed {:?}",
        report.placed_histogram
    );
    assert!(!report.fluid_omitted.contains_key("minecraft:water"));
    // Placed blocks are starter set only.
    for id in report.placed_histogram.keys() {
        assert!(
            world
                .registries
                .block_by_name(id.trim_start_matches("minecraft:"))
                .is_some(),
            "placed non-starter {id}"
        );
    }
    // Top block at (-32, 0) is grass at y=70 (above sea level 63).
    let mut top = None;
    for y in (-64..320).rev() {
        let state = chunk.get_block_state_xyz(-32, y, 0);
        if !state.is_air() {
            top = Some((y, state.get_block_id()));
            break;
        }
    }
    assert_eq!(top, Some((70, GRASS_BLOCK_ID)));
}

#[test]
fn ocean_chunk_fluid_omission_matches_decision() {
    // Seed 42 chunk (0,0) is mostly below sea level: G9
    // places real water (was omitted-counted pre-G9);
    // lava remains omitted-counted (G10).
    let world = overworld(42);
    let (chunk, report) = world.generate(ChunkPos::new(0, 0));
    assert_eq!(
        report.water_placed, 4828,
        "placed {:?}",
        report.placed_histogram
    );
    assert!(!report.fluid_omitted.contains_key("minecraft:water"));
    let mut fluid_columns = 0;
    for z in 0..16 {
        for x in 0..16 {
            if let Some(fluid_y) = report.fluid_top[x + z * 16] {
                fluid_columns += 1;
                // G9: fluid top is real water (id 37), or
                // decoration leaves/log above it.
                let at_fluid_top = chunk.get_block_state_xyz(x as i32, fluid_y, z as i32);
                assert!(
                    at_fluid_top.get_block_id() == 37
                        || at_fluid_top.get_block_id() == 94
                        || at_fluid_top.get_block_id() == 51,
                    "fluid top must be placed water/decoration, got {}",
                    at_fluid_top.get_block_id()
                );
                assert!(fluid_y < 63, "sea fluid below sea level");
            }
        }
    }
    assert!(fluid_columns > 0);
}

#[test]
fn heightmaps_consistent_with_placed_blocks() {
    let world = overworld(42);
    let (mut chunk, _) = world.generate(ChunkPos::new(-2, 0));
    for z in 0..16 {
        for x in 0..16 {
            let mut top = -65;
            for y in (-64..320).rev() {
                if !chunk.get_block_state_xyz(-32 + x, y, z).is_air() {
                    top = y;
                    break;
                }
            }
            // FINAL heightmaps track decoration; WG heightmaps
            // stay at the terrain prime (OG status order).
            assert_eq!(chunk.get_height(Types::WorldSurface, x, z), top);
            assert!(chunk.get_height(Types::WorldSurfaceWg, x, z) <= top);
            assert!(chunk.get_height(Types::OceanFloorWg, x, z) <= top);
            assert!(chunk.get_height(Types::MotionBlocking, x, z) <= top);
            assert!(chunk.get_height(Types::MotionBlockingNoLeaves, x, z) <= top);
        }
    }
}

#[test]
#[ignore]
fn timing_release() {
    let world = overworld(1);
    let start = Instant::now();
    let _ = world.generate(ChunkPos::new(0, 0));
    println!("1 chunk: {:?}", start.elapsed());
    let start = Instant::now();
    for cx in -2..=2 {
        for cz in -2..=2 {
            let _ = world.generate(ChunkPos::new(cx, cz));
        }
    }
    println!("5x5 chunks: {:?}", start.elapsed());
}
