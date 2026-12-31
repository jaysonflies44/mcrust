//! Port of `net/minecraft/sounds/SoundSource` (G2 subset)
//! — TESTED_PARTIAL. Values in OG order with getName()
//! storage names; captions are soundCategory.<name>.
//! G12: categories wired to options sliders + engine.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundSource {
    Master,
    Music,
    Record,
    Weather,
    Block,
    Hostile,
    Neutral,
    Player,
    Ambient,
    Voice,
    Ui,
}

impl SoundSource {
    pub const VALUES: [SoundSource; 11] = [
        SoundSource::Master,
        SoundSource::Music,
        SoundSource::Record,
        SoundSource::Weather,
        SoundSource::Block,
        SoundSource::Hostile,
        SoundSource::Neutral,
        SoundSource::Player,
        SoundSource::Ambient,
        SoundSource::Voice,
        SoundSource::Ui,
    ];
    pub fn get_name(&self) -> &'static str {
        match self {
            SoundSource::Master => "master",
            SoundSource::Music => "music",
            SoundSource::Record => "record",
            SoundSource::Weather => "weather",
            SoundSource::Block => "block",
            SoundSource::Hostile => "hostile",
            SoundSource::Neutral => "neutral",
            SoundSource::Player => "player",
            SoundSource::Ambient => "ambient",
            SoundSource::Voice => "voice",
            SoundSource::Ui => "ui",
        }
    }
}
