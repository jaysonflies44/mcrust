//! Port of `net/minecraft/client/resources/sounds/Sound`
//! — G12, TESTED_PARTIAL. One sounds.json entry: location
//! (file path stem under sounds/, or an event id when
//! type=event), sampled volume/pitch (ConstantFloat in
//! vanilla data; the serializer defaults both to 1.0),
//! weight (default 1), stream/preload (default false),
//! attenuationDistance (default 16). Defaults verified
//! against SoundEventRegistrationSerializer.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundType {
    File,
    SoundEvent,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sound {
    pub location: String,
    pub volume: f32,
    pub pitch: f32,
    pub weight: i32,
    pub kind: SoundType,
    pub stream: bool,
    pub preload: bool,
    pub attenuation_distance: i32,
}

impl Sound {
    pub fn file(location: String) -> Self {
        Self {
            location,
            volume: 1.0,
            pitch: 1.0,
            weight: 1,
            kind: SoundType::File,
            stream: false,
            preload: false,
            attenuation_distance: 16,
        }
    }

    /// Sound.getPath: SOUND_LISTER FileToIdConverter
    /// ("sounds", ".ogg") id -> file.
    pub fn get_path(&self) -> String {
        format!("sounds/{}.ogg", self.location)
    }

    /// Sound.getAttenuationDistance(volume):
    /// max(volume, 1) * attenuationDistance.
    pub fn get_attenuation_distance(&self, volume: f32) -> f32 {
        volume.max(1.0) * self.attenuation_distance as f32
    }
}
