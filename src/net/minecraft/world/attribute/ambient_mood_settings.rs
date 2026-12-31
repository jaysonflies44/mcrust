//! Port of `net/minecraft/world/attribute/AmbientMoodSettings`
//! — G12, TESTED_PARTIAL. LEGACY_CAVE_SETTINGS =
//! (AMBIENT_CAVE, tickDelay 6000, blockSearchExtent 8,
//! soundPositionOffset 2.0); the overworld dimension type
//! carries the same mood values in its
//! minecraft:audio/ambient_sounds attribute (JAR data,
//! evidence_g12.py).

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AmbientMoodSettings {
    pub sound_event: &'static str,
    pub tick_delay: i32,
    pub block_search_extent: i32,
    pub sound_position_offset: f64,
}

pub const LEGACY_CAVE_SETTINGS: AmbientMoodSettings = AmbientMoodSettings {
    sound_event: crate::net::minecraft::sounds::sound_events::AMBIENT_CAVE,
    tick_delay: 6000,
    block_search_extent: 8,
    sound_position_offset: 2.0,
};
