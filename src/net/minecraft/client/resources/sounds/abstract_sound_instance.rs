//! Port of
//! `net/minecraft/client/resources/sounds/AbstractSoundInstance`
//! — G12 subset, TESTED_PARTIAL. Field defaults: volume
//! 1, pitch 1, attenuation LINEAR, relative false,
//! looping false, delay 0. getVolume/getPitch multiply
//! the instance value by the selected Sound's sampled
//! value (ConstantFloat for vanilla entries).

use super::sound::Sound;
use super::sound_instance::Attenuation;
use crate::net::minecraft::sounds::sound_source::SoundSource;

#[derive(Clone, Debug, PartialEq)]
pub struct AbstractSoundInstance {
    pub identifier: String,
    pub source: SoundSource,
    pub volume: f32,
    pub pitch: f32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub looping: bool,
    pub delay: i32,
    pub attenuation: Attenuation,
    pub relative: bool,
    /// The weighted-selected Sound (resolveAndSelectSound).
    pub sound: Option<Sound>,
}

impl AbstractSoundInstance {
    pub fn new(identifier: &str, source: SoundSource) -> Self {
        Self {
            identifier: identifier.to_string(),
            source,
            volume: 1.0,
            pitch: 1.0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            looping: false,
            delay: 0,
            attenuation: Attenuation::Linear,
            relative: false,
            sound: None,
        }
    }

    /// getVolume: volume * sound.getVolume().sample(random).
    pub fn get_volume(&self) -> f32 {
        self.volume * self.sound.as_ref().map(|s| s.volume).unwrap_or(1.0)
    }

    /// getPitch: pitch * sound.getPitch().sample(random).
    pub fn get_pitch(&self) -> f32 {
        self.pitch * self.sound.as_ref().map(|s| s.pitch).unwrap_or(1.0)
    }
}
