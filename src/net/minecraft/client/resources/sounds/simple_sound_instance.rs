//! Port of
//! `net/minecraft/client/resources/sounds/SimpleSoundInstance`
//! — G12 subset, TESTED_PARTIAL. Constructors/factories
//! the starter scope uses, with exact OG parameters:
//! positional (LINEAR, block centre +0.5), forUI
//! (UI source, volume 0.25, pitch 1, NONE, relative),
//! forMusic (MUSIC, 1/1, NONE, relative),
//! forAmbientAddition/forLocalAmbience (AMBIENT, NONE,
//! relative), forAmbientMood (AMBIENT, LINEAR at pos).

use super::abstract_sound_instance::AbstractSoundInstance;
use super::sound_instance::Attenuation;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::sounds::sound_source::SoundSource;

pub type SimpleSoundInstance = AbstractSoundInstance;

#[allow(clippy::too_many_arguments)]
fn base(
    identifier: &str,
    source: SoundSource,
    volume: f32,
    pitch: f32,
    attenuation: Attenuation,
    x: f64,
    y: f64,
    z: f64,
    relative: bool,
) -> SimpleSoundInstance {
    let mut instance = AbstractSoundInstance::new(identifier, source);
    instance.volume = volume;
    instance.pitch = pitch;
    instance.attenuation = attenuation;
    instance.x = x;
    instance.y = y;
    instance.z = z;
    instance.relative = relative;
    instance
}

/// Positional constructor (x, y, z): LINEAR attenuation.
pub fn positional(
    identifier: &str,
    source: SoundSource,
    volume: f32,
    pitch: f32,
    x: f64,
    y: f64,
    z: f64,
) -> SimpleSoundInstance {
    base(
        identifier,
        source,
        volume,
        pitch,
        Attenuation::Linear,
        x,
        y,
        z,
        false,
    )
}

/// BlockPos constructor: pos + 0.5 on every axis.
pub fn at_block(
    identifier: &str,
    source: SoundSource,
    volume: f32,
    pitch: f32,
    pos: BlockPos,
) -> SimpleSoundInstance {
    positional(
        identifier,
        source,
        volume,
        pitch,
        pos.get_x() as f64 + 0.5,
        pos.get_y() as f64 + 0.5,
        pos.get_z() as f64 + 0.5,
    )
}

/// forUI(sound) = forUI(sound, pitch 1.0, volume 0.25).
pub fn for_ui(identifier: &str) -> SimpleSoundInstance {
    for_ui_with(identifier, 1.0, 0.25)
}

pub fn for_ui_with(identifier: &str, pitch: f32, volume: f32) -> SimpleSoundInstance {
    base(
        identifier,
        SoundSource::Ui,
        volume,
        pitch,
        Attenuation::None,
        0.0,
        0.0,
        0.0,
        true,
    )
}

/// forMusic(sound): MUSIC, volume 1, pitch 1, NONE, relative.
pub fn for_music(identifier: &str) -> SimpleSoundInstance {
    base(
        identifier,
        SoundSource::Music,
        1.0,
        1.0,
        Attenuation::None,
        0.0,
        0.0,
        0.0,
        true,
    )
}

/// forLocalAmbience(sound, pitch, volume): AMBIENT, NONE, relative.
pub fn for_local_ambience(identifier: &str, pitch: f32, volume: f32) -> SimpleSoundInstance {
    base(
        identifier,
        SoundSource::Ambient,
        volume,
        pitch,
        Attenuation::None,
        0.0,
        0.0,
        0.0,
        true,
    )
}

/// forAmbientAddition(sound) = forLocalAmbience(sound, 1, 1).
pub fn for_ambient_addition(identifier: &str) -> SimpleSoundInstance {
    for_local_ambience(identifier, 1.0, 1.0)
}

/// forAmbientMood(sound, random, x, y, z): AMBIENT 1/1 LINEAR.
pub fn for_ambient_mood(identifier: &str, x: f64, y: f64, z: f64) -> SimpleSoundInstance {
    positional(identifier, SoundSource::Ambient, 1.0, 1.0, x, y, z)
}
