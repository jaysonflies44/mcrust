//! Module mirror of original package `net.minecraft.world.level.biome`
//! (B1 layout; G8 biome system hand-maintained).

pub mod biome;
pub mod biome_generation_settings;
pub mod biome_manager;
pub mod biome_special_effects;
pub mod biomes;
pub mod cached_chunk_biome_resolver;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod climate;
#[allow(non_snake_case)] // ledger naming: Java $ -> __
pub mod climate__parameter;
pub mod feature_sorter;
pub mod multi_noise_biome_source;
pub mod multi_noise_biome_source_parameter_list;
pub mod noise_biome_chunk;
pub mod overworld_biome_builder;
