//! Port of
//! `net/minecraft/client/resources/sounds/SoundInstance`
//! — G12 subset, TESTED_PARTIAL: the Attenuation enum and
//! the instance field set the engine consumes. OG is an
//! interface; AbstractSoundInstance carries the fields.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attenuation {
    None,
    Linear,
}
