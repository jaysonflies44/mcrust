//! Port of `net/minecraft/world/level/levelgen/GenerationStep`
//! — G8, TESTED_PARTIAL. Step order from decompiled OG
//! 2026-12-31; biome feature lists are indexed by these steps.

pub const STEP_NAMES: [&str; 11] = [
    "raw_generation",
    "lakes",
    "local_modifications",
    "underground_structures",
    "surface_structures",
    "strongholds",
    "underground_ores",
    "underground_decoration",
    "fluid_springs",
    "vegetal_decoration",
    "top_layer_modification",
];

pub const STEP_COUNT: usize = 11;
