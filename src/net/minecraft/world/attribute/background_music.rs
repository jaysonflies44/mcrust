//! Port of `net/minecraft/world/attribute/BackgroundMusic`
//! — G12 subset, TESTED_PARTIAL. OVERWORLD =
//! (default GAME, creative CREATIVE, underwater none),
//! matching dimension_type/overworld.json
//! minecraft:audio/background_music. Biome-specific
//! overrides (music.overworld.* etc.) are deferred,
//! stated: selection uses the dimension values.

use crate::net::minecraft::sounds::music::Music;
use crate::net::minecraft::sounds::musics;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackgroundMusic {
    pub default_music: Option<Music>,
    pub creative_music: Option<Music>,
    pub underwater_music: Option<Music>,
}

pub const OVERWORLD: BackgroundMusic = BackgroundMusic {
    default_music: Some(musics::GAME),
    creative_music: Some(musics::CREATIVE),
    underwater_music: None,
};

impl BackgroundMusic {
    /// select(isCreative, isUnderwater).
    pub fn select(&self, is_creative: bool, is_underwater: bool) -> Option<Music> {
        if is_underwater && self.underwater_music.is_some() {
            return self.underwater_music;
        }
        if is_creative && self.creative_music.is_some() {
            return self.creative_music;
        }
        self.default_music
    }
}
