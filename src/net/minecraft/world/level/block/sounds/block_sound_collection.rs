//! Port of
//! `net/minecraft/world/level/block/sounds/BlockSoundCollection`
//! — G12, TESTED_PARTIAL. Record of the five block sound
//! slots in OG order (break, step, place, hit, fall);
//! createIds builds `block.<name>.<action>` identifiers.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockSoundCollection<T> {
    pub break_sound: T,
    pub step_sound: T,
    pub place_sound: T,
    pub hit_sound: T,
    pub fall_sound: T,
}

impl<T: Copy> BlockSoundCollection<T> {
    pub fn create(value: T) -> Self {
        Self {
            break_sound: value,
            step_sound: value,
            place_sound: value,
            hit_sound: value,
            fall_sound: value,
        }
    }
}

impl BlockSoundCollection<&'static str> {
    /// createIds(base): block.<base>.break/step/place/hit/fall.
    /// Starter set names are static, so the ids are too
    /// (leaked once per set at first use is avoided by the
    /// explicit table in block_sound_sets.rs; this helper
    /// exists for the mapping test).
    pub fn ids_for(base: &str) -> [String; 5] {
        [
            format!("block.{base}.break"),
            format!("block.{base}.step"),
            format!("block.{base}.place"),
            format!("block.{base}.hit"),
            format!("block.{base}.fall"),
        ]
    }
}
