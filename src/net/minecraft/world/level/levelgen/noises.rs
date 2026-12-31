//! Port of `net/minecraft/world/level/levelgen/Noises` — C3a,
//! TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30.
//!
//! Adaptation: `ResourceKey<NormalNoise>` keys (Registries.NOISE) are
//! realised as their identifiers — `createKey(name)` is
//! `ResourceKey.create(Registries.NOISE,
//! Identifier.withDefaultNamespace(name))`, so the identifier is the
//! exact identity used for seeding (`fromHashOf(name.identifier())`).

use std::collections::HashMap;
use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;

fn create_key(name: &str) -> Identifier {
    Identifier::with_default_namespace(name)
}

pub fn temperature() -> Identifier {
    create_key("temperature")
}
pub fn vegetation() -> Identifier {
    create_key("vegetation")
}
pub fn continentalness() -> Identifier {
    create_key("continentalness")
}
pub fn erosion() -> Identifier {
    create_key("erosion")
}
pub fn temperature_large() -> Identifier {
    create_key("temperature_large")
}
pub fn vegetation_large() -> Identifier {
    create_key("vegetation_large")
}
pub fn continentalness_large() -> Identifier {
    create_key("continentalness_large")
}
pub fn erosion_large() -> Identifier {
    create_key("erosion_large")
}
pub fn ridge() -> Identifier {
    create_key("ridge")
}
pub fn shift() -> Identifier {
    create_key("offset")
}
pub fn temperature_nether() -> Identifier {
    create_key("nether/temperature")
}
pub fn vegetation_nether() -> Identifier {
    create_key("nether/vegetation")
}
pub fn aquifer_barrier() -> Identifier {
    create_key("aquifer_barrier")
}
pub fn aquifer_fluid_level_floodedness() -> Identifier {
    create_key("aquifer_fluid_level_floodedness")
}
pub fn aquifer_lava() -> Identifier {
    create_key("aquifer_lava")
}
pub fn aquifer_fluid_level_spread() -> Identifier {
    create_key("aquifer_fluid_level_spread")
}
pub fn pillar() -> Identifier {
    create_key("pillar")
}
pub fn pillar_rareness() -> Identifier {
    create_key("pillar_rareness")
}
pub fn pillar_thickness() -> Identifier {
    create_key("pillar_thickness")
}
pub fn spaghetti_2d() -> Identifier {
    create_key("spaghetti_2d")
}
pub fn spaghetti_2d_elevation() -> Identifier {
    create_key("spaghetti_2d_elevation")
}
pub fn spaghetti_2d_modulator() -> Identifier {
    create_key("spaghetti_2d_modulator")
}
pub fn spaghetti_2d_thickness() -> Identifier {
    create_key("spaghetti_2d_thickness")
}
pub fn spaghetti_3d_1() -> Identifier {
    create_key("spaghetti_3d_1")
}
pub fn spaghetti_3d_2() -> Identifier {
    create_key("spaghetti_3d_2")
}
pub fn spaghetti_3d_rarity() -> Identifier {
    create_key("spaghetti_3d_rarity")
}
pub fn spaghetti_3d_thickness() -> Identifier {
    create_key("spaghetti_3d_thickness")
}
pub fn spaghetti_roughness() -> Identifier {
    create_key("spaghetti_roughness")
}
pub fn spaghetti_roughness_modulator() -> Identifier {
    create_key("spaghetti_roughness_modulator")
}
pub fn cave_entrance() -> Identifier {
    create_key("cave_entrance")
}
pub fn cave_layer() -> Identifier {
    create_key("cave_layer")
}
pub fn cave_cheese() -> Identifier {
    create_key("cave_cheese")
}
pub fn ore_veininess() -> Identifier {
    create_key("ore_veininess")
}
pub fn ore_vein_a() -> Identifier {
    create_key("ore_vein_a")
}
pub fn ore_vein_b() -> Identifier {
    create_key("ore_vein_b")
}
pub fn ore_gap() -> Identifier {
    create_key("ore_gap")
}
pub fn noodle() -> Identifier {
    create_key("noodle")
}
pub fn noodle_thickness() -> Identifier {
    create_key("noodle_thickness")
}
pub fn noodle_ridge_a() -> Identifier {
    create_key("noodle_ridge_a")
}
pub fn noodle_ridge_b() -> Identifier {
    create_key("noodle_ridge_b")
}
pub fn jagged() -> Identifier {
    create_key("jagged")
}
pub fn surface() -> Identifier {
    create_key("surface")
}
pub fn surface_secondary() -> Identifier {
    create_key("surface_secondary")
}
pub fn clay_bands_offset() -> Identifier {
    create_key("clay_bands_offset")
}
pub fn badlands_pillar() -> Identifier {
    create_key("badlands_pillar")
}
pub fn badlands_pillar_roof() -> Identifier {
    create_key("badlands_pillar_roof")
}
pub fn badlands_surface() -> Identifier {
    create_key("badlands_surface")
}
pub fn iceberg_pillar() -> Identifier {
    create_key("iceberg_pillar")
}
pub fn iceberg_pillar_roof() -> Identifier {
    create_key("iceberg_pillar_roof")
}
pub fn iceberg_surface() -> Identifier {
    create_key("iceberg_surface")
}
pub fn ice_cave_gradient() -> Identifier {
    create_key("ice_cave_gradient")
}
pub fn sulfur_cave_gradient() -> Identifier {
    create_key("sulfur_cave_gradient")
}
pub fn swamp() -> Identifier {
    create_key("surface_swamp")
}
pub fn calcite() -> Identifier {
    create_key("calcite")
}
pub fn gravel() -> Identifier {
    create_key("gravel")
}
pub fn powder_snow() -> Identifier {
    create_key("powder_snow")
}
pub fn packed_ice() -> Identifier {
    create_key("packed_ice")
}
pub fn ice() -> Identifier {
    create_key("ice")
}
pub fn soul_sand_layer() -> Identifier {
    create_key("soul_sand_layer")
}
pub fn gravel_layer() -> Identifier {
    create_key("gravel_layer")
}
pub fn patch() -> Identifier {
    create_key("patch")
}
pub fn small_patch() -> Identifier {
    create_key("small_patch")
}
pub fn netherrack() -> Identifier {
    create_key("netherrack")
}
pub fn nether_wart() -> Identifier {
    create_key("nether_wart")
}
pub fn nether_state_selector() -> Identifier {
    create_key("nether_state_selector")
}

/// `instantiate(HolderGetter<NormalNoise>, PositionalRandomFactory,
/// ResourceKey<NormalNoise>)`: look the parameters up (throw if
/// absent) and create the noise from `context.fromHashOf(identifier)`.
pub fn instantiate(
    noises: &HashMap<Identifier, NormalNoise>,
    context: &dyn PositionalRandomFactory,
    name: &Identifier,
) -> Rc<dyn Noise> {
    let parameters = noises
        .get(name)
        .unwrap_or_else(|| panic!("No noise parameters registered for {name}"));
    let mut random = context.from_hash_of_str(&name.to_string());
    Rc::new(parameters.create(random.as_mut()))
}
