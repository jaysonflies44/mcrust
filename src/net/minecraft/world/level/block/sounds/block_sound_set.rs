//! Port of
//! `net/minecraft/world/level/block/sounds/BlockSoundSet`
//! — G12, TESTED_PARTIAL. In 26.4.1 this replaced the old
//! SoundType enum: a data-driven record (volume, pitch,
//! optional break/step/place/hit/fall SoundEvents) loaded
//! from `data/minecraft/block_sound_set/<name>.json` in
//! the client JAR. Codec ranges: volume 1e-5..10 default
//! 1.0, pitch 1e-5..2 default 1.0. EMPTY = 1.0/1.0 with no
//! sounds (BlockBehaviour noSound / unknown set).

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockSoundSet {
    pub volume: f32,
    pub pitch: f32,
    pub break_sound: Option<&'static str>,
    pub step_sound: Option<&'static str>,
    pub place_sound: Option<&'static str>,
    pub hit_sound: Option<&'static str>,
    pub fall_sound: Option<&'static str>,
}

impl BlockSoundSet {
    pub const EMPTY: BlockSoundSet = BlockSoundSet {
        volume: 1.0,
        pitch: 1.0,
        break_sound: None,
        step_sound: None,
        place_sound: None,
        hit_sound: None,
        fall_sound: None,
    };

    /// A set whose five events are block.<name>.<action>
    /// at the codec defaults (every starter set in the JAR
    /// omits volume/pitch, verified evidence_g12.py).
    pub const fn starter(
        break_sound: &'static str,
        step_sound: &'static str,
        place_sound: &'static str,
        hit_sound: &'static str,
        fall_sound: &'static str,
    ) -> Self {
        Self {
            volume: 1.0,
            pitch: 1.0,
            break_sound: Some(break_sound),
            step_sound: Some(step_sound),
            place_sound: Some(place_sound),
            hit_sound: Some(hit_sound),
            fall_sound: Some(fall_sound),
        }
    }
}
