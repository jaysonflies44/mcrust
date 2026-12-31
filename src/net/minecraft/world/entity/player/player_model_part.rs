//! Port of `net/minecraft/world/entity/player/PlayerModelPart`
//! (G2 subset) — TESTED_PARTIAL. Values in OG order;
//! storage modelPart_<name>, captions options.modelPart.*.
//! Player model rendering absent (stored only).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerModelPart {
    Cape,
    Jacket,
    LeftSleeve,
    RightSleeve,
    LeftPantsLeg,
    RightPantsLeg,
    Hat,
}

impl PlayerModelPart {
    pub const VALUES: [PlayerModelPart; 7] = [
        PlayerModelPart::Cape,
        PlayerModelPart::Jacket,
        PlayerModelPart::LeftSleeve,
        PlayerModelPart::RightSleeve,
        PlayerModelPart::LeftPantsLeg,
        PlayerModelPart::RightPantsLeg,
        PlayerModelPart::Hat,
    ];
    pub fn get_name(&self) -> &'static str {
        match self {
            PlayerModelPart::Cape => "cape",
            PlayerModelPart::Jacket => "jacket",
            PlayerModelPart::LeftSleeve => "left_sleeve",
            PlayerModelPart::RightSleeve => "right_sleeve",
            PlayerModelPart::LeftPantsLeg => "left_pants_leg",
            PlayerModelPart::RightPantsLeg => "right_pants_leg",
            PlayerModelPart::Hat => "hat",
        }
    }
}
