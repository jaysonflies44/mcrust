//! Port of `net/minecraft/world/level/biome/Biomes` — G8,
//! TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! 2026-12-31.
//!
//! The 68 biome keys in OG declaration order; the index in this
//! table is the biome id used in chunk biome containers and as
//! the registry id (datapack registry order follows the same
//! bootstrap order for the built-in set). Plains is id 1, not 0
//! (the_void is 0) — the pre-G8 factory default 0 was wrong.

pub const NAMES: [&str; 68] = [
    "the_void",
    "plains",
    "sunflower_plains",
    "snowy_plains",
    "ice_spikes",
    "desert",
    "swamp",
    "mangrove_swamp",
    "forest",
    "flower_forest",
    "birch_forest",
    "dappled_forest",
    "dark_forest",
    "pale_garden",
    "old_growth_birch_forest",
    "old_growth_pine_taiga",
    "old_growth_spruce_taiga",
    "taiga",
    "snowy_taiga",
    "savanna",
    "savanna_plateau",
    "windswept_hills",
    "windswept_gravelly_hills",
    "windswept_forest",
    "windswept_savanna",
    "jungle",
    "sparse_jungle",
    "bamboo_jungle",
    "badlands",
    "eroded_badlands",
    "wooded_badlands",
    "meadow",
    "cherry_grove",
    "grove",
    "snowy_slopes",
    "frozen_peaks",
    "jagged_peaks",
    "stony_peaks",
    "river",
    "frozen_river",
    "beach",
    "snowy_beach",
    "stony_shore",
    "warm_ocean",
    "lukewarm_ocean",
    "deep_lukewarm_ocean",
    "ocean",
    "deep_ocean",
    "cold_ocean",
    "deep_cold_ocean",
    "frozen_ocean",
    "deep_frozen_ocean",
    "mushroom_fields",
    "dripstone_caves",
    "lush_caves",
    "deep_dark",
    "sulfur_caves",
    "ice_caves",
    "nether_wastes",
    "warped_forest",
    "crimson_forest",
    "soul_sand_valley",
    "basalt_deltas",
    "the_end",
    "end_highlands",
    "end_midlands",
    "small_end_islands",
    "end_barrens",
];

pub const THE_VOID: i32 = 0;
pub const PLAINS: i32 = 1;

pub fn id_of(name: &str) -> Option<i32> {
    let path = name.strip_prefix("minecraft:").unwrap_or(name);
    NAMES.iter().position(|n| *n == path).map(|i| i as i32)
}

pub fn name_of(id: i32) -> Option<&'static str> {
    NAMES.get(id as usize).copied()
}

/// Full identifier string, e.g. `minecraft:plains`.
pub fn identifier_of(id: i32) -> Option<String> {
    name_of(id).map(|n| format!("minecraft:{n}"))
}
