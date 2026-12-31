//! Port of
//! `net/minecraft/world/level/block/sounds/BlockSoundSets`
//! — G12 starter subset, TESTED_PARTIAL. OG holds
//! ResourceKeys; the values live in JAR data
//! `data/minecraft/block_sound_set/<name>.json`. The
//! sets the starter blocks use are transcribed
//! (stone = BlockBehaviour.Properties default; grass,
//! gravel, wood, sand, glass, snow, ice, packed_ice,
//! blue_ice explicit in Blocks), each
//! verified field-by-field against the JAR JSON by
//! tools/evidence_g12.py. Other sets are deferred.

use super::block_sound_set::BlockSoundSet;

pub const STONE: BlockSoundSet = BlockSoundSet::starter(
    "block.stone.break",
    "block.stone.step",
    "block.stone.place",
    "block.stone.hit",
    "block.stone.fall",
);
pub const GRASS: BlockSoundSet = BlockSoundSet::starter(
    "block.grass.break",
    "block.grass.step",
    "block.grass.place",
    "block.grass.hit",
    "block.grass.fall",
);
pub const GRAVEL: BlockSoundSet = BlockSoundSet::starter(
    "block.gravel.break",
    "block.gravel.step",
    "block.gravel.place",
    "block.gravel.hit",
    "block.gravel.fall",
);
pub const WOOD: BlockSoundSet = BlockSoundSet::starter(
    "block.wood.break",
    "block.wood.step",
    "block.wood.place",
    "block.wood.hit",
    "block.wood.fall",
);
pub const SAND: BlockSoundSet = BlockSoundSet::starter(
    "block.sand.break",
    "block.sand.step",
    "block.sand.place",
    "block.sand.hit",
    "block.sand.fall",
);
pub const GLASS: BlockSoundSet = BlockSoundSet::starter(
    "block.glass.break",
    "block.glass.step",
    "block.glass.place",
    "block.glass.hit",
    "block.glass.fall",
);

pub const SNOW: BlockSoundSet = BlockSoundSet::starter(
    "block.snow.break",
    "block.snow.step",
    "block.snow.place",
    "block.snow.hit",
    "block.snow.fall",
);
pub const ICE: BlockSoundSet = BlockSoundSet::starter(
    "block.ice.break",
    "block.ice.step",
    "block.ice.place",
    "block.ice.hit",
    "block.ice.fall",
);
pub const PACKED_ICE: BlockSoundSet = BlockSoundSet::starter(
    "block.packed_ice.break",
    "block.packed_ice.step",
    "block.packed_ice.place",
    "block.packed_ice.hit",
    "block.packed_ice.fall",
);
pub const BLUE_ICE: BlockSoundSet = BlockSoundSet::starter(
    "block.blue_ice.break",
    "block.blue_ice.step",
    "block.blue_ice.place",
    "block.blue_ice.hit",
    "block.blue_ice.fall",
);

/// J dappled sets (JAR block_sound_set JSON): poplar_leaves
/// and leaf_litter carry all five events; red_shrub carries
/// only break + place (step/hit/fall absent in OG data).
pub const POPLAR_LEAVES: BlockSoundSet = BlockSoundSet::starter(
    "block.poplar_leaves.break",
    "block.poplar_leaves.step",
    "block.poplar_leaves.place",
    "block.poplar_leaves.hit",
    "block.poplar_leaves.fall",
);
pub const LEAF_LITTER: BlockSoundSet = BlockSoundSet::starter(
    "block.leaf_litter.break",
    "block.leaf_litter.step",
    "block.leaf_litter.place",
    "block.leaf_litter.hit",
    "block.leaf_litter.fall",
);
pub const RED_SHRUB: BlockSoundSet = BlockSoundSet {
    volume: 1.0,
    pitch: 1.0,
    break_sound: Some("block.red_shrub.break"),
    step_sound: None,
    place_sound: Some("block.red_shrub.place"),
    hit_sound: None,
    fall_sound: None,
};

/// Resolve a starter set by its registry name (the name
/// BlockBehaviour.Properties.sound stored). Unknown or
/// absent (noSound) resolves to EMPTY, exactly like
/// BlockStateBase.getSounds(level) orElse(EMPTY).
pub fn by_name(name: Option<&str>) -> BlockSoundSet {
    match name {
        Some("stone") => STONE,
        Some("grass") => GRASS,
        Some("gravel") => GRAVEL,
        Some("wood") => WOOD,
        Some("sand") => SAND,
        Some("glass") => GLASS,
        Some("snow") => SNOW,
        Some("ice") => ICE,
        Some("packed_ice") => PACKED_ICE,
        Some("blue_ice") => BLUE_ICE,
        Some("poplar_leaves") => POPLAR_LEAVES,
        Some("leaf_litter") => LEAF_LITTER,
        Some("red_shrub") => RED_SHRUB,
        _ => BlockSoundSet::EMPTY,
    }
}
