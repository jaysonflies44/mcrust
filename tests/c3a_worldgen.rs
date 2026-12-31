//! C3a worldgen integration tests: parse the real overworld noise
//! settings + density graph + noise parameters from the extracted
//! JAR data, build RandomState from a seed, and evaluate
//! final_density / chunk_surface_level.
//!
//! Value assertions are sign/finiteness sanity derived from the
//! first actual evaluation on 2026-12-30 (seed 12345, land column
//! x=100 z=-50 with chunk_surface_level 122; ocean-ish column x=0
//! z=0 with chunk_surface_level 32), plus exact reproducibility
//! across two independently built RandomStates. They are not a Java
//! oracle.

#[path = "c3a_common.rs"]
mod common;

use std::time::Instant;

use mcrust::net::minecraft::world::level::levelgen::densityfunction::density_sampler_set::DensitySamplerSet;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

#[test]
fn overworld_settings_parse() {
    let (settings, state) = common::overworld_random_state(12345);
    assert_eq!(settings.sea_level, 63);
    assert_eq!(settings.noise_settings.min_y, -64);
    assert_eq!(settings.noise_settings.height, 384);
    assert!(!settings.use_legacy_random_source);
    assert!(!settings.disable_mob_generation);
    assert_eq!(settings.default_fluid.to_string(), "minecraft:water");
    assert_eq!(settings.material_rule.to_string(), "minecraft:overworld");
    assert_eq!(settings.spawn_target.len(), 2);
    assert!(settings.aquifers.is_some());
    assert_eq!(state.seed(), 12345);
    assert_eq!(state.vertical_anchors().sea_level, 63);
    assert_eq!(state.vertical_anchors().min_y, -64);
    assert_eq!(state.vertical_anchors().max_y(), 319);
}

#[test]
fn final_density_sign_sanity_and_reproducibility() {
    let (settings, state) = common::overworld_random_state(12345);
    let final_density = &settings.noise_router.final_density;
    let chunk_surface = &settings.noise_router.chunk_surface_level;

    // Land column: surface well above sea level.
    let surface = state.sample_block_value_uncached(chunk_surface, 100, 0, -50);
    assert_eq!(surface, 122.0);
    // Deep underground positive, high sky negative.
    assert!(state.sample_block_value_uncached(final_density, 100, -32, -50) > 0.0);
    assert!(state.sample_block_value_uncached(final_density, 100, 63, -50) > 0.0);
    assert!(state.sample_block_value_uncached(final_density, 100, 100, -50) > 0.0);
    assert!(state.sample_block_value_uncached(final_density, 100, 200, -50) < 0.0);
    assert!(state.sample_block_value_uncached(final_density, 100, 319, -50) < 0.0);

    // Ocean-ish column: surface below sea level, density negative
    // at sea level.
    let surface = state.sample_block_value_uncached(chunk_surface, 0, 0, 0);
    assert_eq!(surface, 32.0);
    assert!(state.sample_block_value_uncached(final_density, 0, 63, 0) < 0.0);
    assert!(state.sample_block_value_uncached(final_density, 0, -32, 0) > 0.0);

    // Finite across a column sweep.
    for y in (-64..=319).step_by(16) {
        let v = state.sample_block_value_uncached(final_density, 100, y, -50);
        assert!(v.is_finite(), "y={y} v={v}");
    }

    // Reproducibility: a second RandomState with the same seed
    // (fresh parse + compile) gives bit-identical values.
    let (settings2, state2) = common::overworld_random_state(12345);
    for (x, y, z) in [
        (100, 63, -50),
        (0, 0, 0),
        (-200, 80, 300),
        (1000, -64, 1000),
    ] {
        assert_eq!(
            state
                .sample_block_value_uncached(final_density, x, y, z)
                .to_bits(),
            state2
                .sample_block_value_uncached(&settings2.noise_router.final_density, x, y, z)
                .to_bits(),
            "({x},{y},{z})"
        );
    }

    // Cached-context evaluation agrees with uncached.
    let samplers = state.samplers_with_context(SamplerContext::with_caches());
    for (x, y, z) in [(100, 63, -50), (101, 64, -49), (0, 0, 0)] {
        assert_eq!(
            samplers.sample_value(final_density, x, y, z).to_bits(),
            state
                .sample_block_value_uncached(final_density, x, y, z)
                .to_bits()
        );
    }
}

#[test]
fn different_seed_differs() {
    let (settings, state) = common::overworld_random_state(12345);
    let (settings2, state2) = common::overworld_random_state(54321);
    let a = state.sample_block_value_uncached(&settings.noise_router.final_density, 100, 63, -50);
    let b = state2.sample_block_value_uncached(&settings2.noise_router.final_density, 100, 63, -50);
    assert_ne!(a.to_bits(), b.to_bits(), "seed change must change density");
    let surface_a =
        state.sample_block_value_uncached(&settings.noise_router.chunk_surface_level, 100, 0, -50);
    let surface_b = state2.sample_block_value_uncached(
        &settings2.noise_router.chunk_surface_level,
        100,
        0,
        -50,
    );
    assert_ne!(surface_a, surface_b);
}

#[test]
fn router_functions_all_evaluate_finite() {
    let (settings, state) = common::overworld_random_state(12345);
    let router = &settings.noise_router;
    for (name, function) in [
        ("temperature", &router.temperature),
        ("vegetation", &router.vegetation),
        ("continents", &router.continents),
        ("erosion", &router.erosion),
        ("depth", &router.depth),
        ("ridges", &router.ridges),
        ("chunk_surface_level", &router.chunk_surface_level),
        ("final_density", &router.final_density),
    ] {
        let v = state.sample_block_value_uncached(function, 37, 64, -91);
        assert!(v.is_finite(), "{name} = {v}");
    }
    // Aquifer config functions parse and evaluate too.
    let aquifers = settings.aquifers.as_ref().unwrap();
    for function in [
        &aquifers.barrier_noise,
        &aquifers.fluid_level_floodedness_noise,
        &aquifers.fluid_level_spread_noise,
        &aquifers.lava_noise,
        &aquifers.exclusion,
        &aquifers.surface_level,
    ] {
        let v = state.sample_block_value_uncached(function, 37, 64, -91);
        assert!(v.is_finite(), "aquifer function = {v}");
    }
}

/// Host timing evidence (not a phone claim): evaluate final_density
/// over one chunk column grid (16x16 columns x full height) with a
/// cached sampler context. Prints the duration; asserts only
/// finiteness so the gate stays fast in debug builds (a 4x4x64
/// subgrid). Full-grid numbers are recorded in PORT_STATUS.md from
/// release runs.
#[test]
fn final_density_timing_subgrid() {
    let (settings, state) = common::overworld_random_state(12345);
    let samplers = state.samplers_with_context(SamplerContext::with_caches());
    let start = Instant::now();
    let mut sum = 0.0f64;
    let mut count = 0u64;
    for x in 0..4 {
        for z in 0..4 {
            for y in (-64..320).step_by(6) {
                sum += samplers.sample_value(&settings.noise_router.final_density, x, y, z) as f64;
                count += 1;
            }
        }
    }
    println!(
        "final_density subgrid: {count} samples in {:?} (sum {sum})",
        start.elapsed()
    );
    assert!(sum.is_finite());
}
