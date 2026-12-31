//! G8 biome system tests: registry order, climate math,
//! R-tree vs brute force, parameter list, zoom seed hashing,
//! seed-42 biome distribution.
mod c3b_common;

use std::collections::BTreeMap;

use c3b_common::overworld;
use mcrust::net::minecraft::world::level::biome::biome_manager::BiomeManager;
use mcrust::net::minecraft::world::level::biome::biomes;
use mcrust::net::minecraft::world::level::biome::climate::{Climate, ParameterList};
use mcrust::net::minecraft::world::level::biome::climate__parameter::Parameter;
use mcrust::net::minecraft::world::level::biome::multi_noise_biome_source::MultiNoiseBiomeSource;

#[test]
fn biome_registry_order_and_ids() {
    assert_eq!(biomes::NAMES.len(), 68);
    assert_eq!(biomes::id_of("minecraft:the_void"), Some(0));
    assert_eq!(biomes::id_of("minecraft:plains"), Some(1));
    assert_eq!(biomes::id_of("plains"), Some(1));
    assert_eq!(biomes::name_of(1), Some("plains"));
    assert_eq!(
        biomes::identifier_of(1).as_deref(),
        Some("minecraft:plains")
    );
    assert_eq!(biomes::id_of("minecraft:not_a_biome"), None);
    // All names unique.
    let mut seen = std::collections::HashSet::new();
    for name in biomes::NAMES {
        assert!(seen.insert(name), "duplicate biome {name}");
    }
}

#[test]
fn climate_quantize_and_parameter_distance() {
    assert_eq!(Climate::quantize_coord(0.0), 0);
    assert_eq!(Climate::quantize_coord(1.0), 10000);
    assert_eq!(Climate::quantize_coord(-1.0), -10000);
    assert_eq!(Climate::quantize_coord(0.12345), 1234);
    let parameter = Parameter::span_f32(-0.5, 0.5);
    assert_eq!(parameter.distance(0), 0);
    // OG asymmetry: above = target - max + 1, below = min - target.
    assert_eq!(parameter.distance(6000), 1001);
    assert_eq!(parameter.distance(-6000), 1000);
    let point = Climate::parameters(
        Parameter::point(0.0),
        Parameter::point(0.0),
        Parameter::point(0.0),
        Parameter::point(0.0),
        Parameter::point(0.0),
        Parameter::point(0.0),
        0.0,
    );
    let target = Climate::target(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    // OG distance above = target - max + 1, so an exact point
    // match still contributes 1 per dimension.
    assert_eq!(point.fitness(&target), 6);
    let target = Climate::target(0.1, 0.0, 0.0, 0.0, 0.0, 0.0);
    // distance above a point parameter is target - max + 1 (OG).
    assert_eq!(point.fitness(&target), 1001 * 1001 + 5);
}

#[test]
fn rtree_matches_brute_force() {
    let source = MultiNoiseBiomeSource::overworld();
    let parameters: &ParameterList = source.parameters();
    // Deterministic pseudo-random targets (LCG).
    let mut state = 0x12345678u64;
    let mut next = move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 33) as f32 / (1u64 << 31) as f32) * 2.4 - 1.2
    };
    for _ in 0..2000 {
        let target = Climate::target(next(), next(), next(), next(), next(), next());
        assert_eq!(
            parameters.find_value(&target),
            parameters.find_value_brute_force(&target),
            "R-tree disagrees with brute force at {target:?}"
        );
    }
}

#[test]
fn overworld_parameter_list_shape() {
    let source = MultiNoiseBiomeSource::overworld();
    assert_eq!(source.parameters().values().len(), 7595);
    assert_eq!(source.possible_biomes().len(), 57);
    for expected in [
        "plains",
        "forest",
        "desert",
        "snowy_plains",
        "ocean",
        "dark_forest",
        "lush_caves",
        "deep_dark",
        "eroded_badlands",
        "frozen_ocean",
    ] {
        let id = biomes::id_of(expected).expect("biome exists");
        assert!(
            source.possible_biomes().contains(&id),
            "{expected} must be a possible overworld biome"
        );
    }
    // Nether/end biomes are not possible in the overworld source.
    for excluded in ["nether_wastes", "the_end", "the_void"] {
        let id = biomes::id_of(excluded).expect("biome exists");
        assert!(!source.possible_biomes().contains(&id));
    }
}

#[test]
fn obfuscate_seed_is_sha256_of_little_endian_long() {
    // Guava Hashing.sha256().hashLong(seed).asLong(): SHA-256 of
    // the little-endian long, first 8 digest bytes little-endian.
    // Vector computed independently (Python hashlib).
    assert_eq!(
        BiomeManager::<fn(i32, i32, i32) -> i32>::obfuscate_seed(42),
        -4111196313959201555
    );
    assert_eq!(
        BiomeManager::<fn(i32, i32, i32) -> i32>::obfuscate_seed(0),
        8794265229978523055
    );
}

#[test]
fn seed42_biome_distribution() {
    // Noise biomes at quartY 16 (block y 64) over quart grid
    // [-128, 128)^2 (blocks [-512, 512)^2), seed 42.
    let world = overworld(42);
    let sampler = world.generator.climate_sampler(&world.random_state);
    let source = world.generator.biome_source().clone();
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for quart_x in -128..128 {
        for quart_z in -128..128 {
            let biome = source.get_noise_biome(&sampler.sample(quart_x, 16, quart_z));
            *counts
                .entry(biomes::name_of(biome).unwrap_or("?"))
                .or_insert(0) += 1;
        }
    }
    println!("seed42 biome distribution: {counts:?}");
    assert!(counts.len() >= 5, "biome variety: {counts:?}");
    assert!(
        counts.contains_key("dark_forest") || counts.contains_key("forest"),
        "forest-family biome near spawn: {counts:?}"
    );
    let total: usize = counts.values().sum();
    assert_eq!(total, 256 * 256);
}
