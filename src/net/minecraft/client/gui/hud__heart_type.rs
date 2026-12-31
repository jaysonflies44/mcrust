//! Port of `net/minecraft/client/gui/Hud$HeartType` — G3,
//! TESTED_PARTIAL (tools/evidence_g3.py).

/// OG Hud$HeartType sprite table. Poisoned/withered/frozen
/// need mob effects (absent); their sprite ids are ported
/// but textures are not extracted and forPlayer never
/// selects them in G3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeartType {
    Container,
    Normal,
    Poisoned,
    Withered,
    Absorbing,
    Frozen,
}

impl HeartType {
    /// OG getSprite(hardcore, half, blink).
    pub fn get_sprite(&self, hardcore: bool, half: bool, blink: bool) -> &'static str {
        match (self, hardcore, half, blink) {
            (HeartType::Container, false, _, false) => "hud/heart/container",
            (HeartType::Container, false, _, true) => "hud/heart/container_blinking",
            (HeartType::Container, true, _, false) => "hud/heart/container_hardcore",
            (HeartType::Container, true, _, true) => "hud/heart/container_hardcore_blinking",
            (HeartType::Normal, false, false, false) => "hud/heart/full",
            (HeartType::Normal, false, false, true) => "hud/heart/full_blinking",
            (HeartType::Normal, false, true, false) => "hud/heart/half",
            (HeartType::Normal, false, true, true) => "hud/heart/half_blinking",
            (HeartType::Normal, true, false, false) => "hud/heart/hardcore_full",
            (HeartType::Normal, true, false, true) => "hud/heart/hardcore_full_blinking",
            (HeartType::Normal, true, true, false) => "hud/heart/hardcore_half",
            (HeartType::Normal, true, true, true) => "hud/heart/hardcore_half_blinking",
            (HeartType::Poisoned, false, false, false) => "hud/heart/poisoned_full",
            (HeartType::Poisoned, false, false, true) => "hud/heart/poisoned_full_blinking",
            (HeartType::Poisoned, false, true, false) => "hud/heart/poisoned_half",
            (HeartType::Poisoned, false, true, true) => "hud/heart/poisoned_half_blinking",
            (HeartType::Poisoned, true, false, false) => "hud/heart/poisoned_hardcore_full",
            (HeartType::Poisoned, true, false, true) => "hud/heart/poisoned_hardcore_full_blinking",
            (HeartType::Poisoned, true, true, false) => "hud/heart/poisoned_hardcore_half",
            (HeartType::Poisoned, true, true, true) => "hud/heart/poisoned_hardcore_half_blinking",
            (HeartType::Withered, false, false, false) => "hud/heart/withered_full",
            (HeartType::Withered, false, false, true) => "hud/heart/withered_full_blinking",
            (HeartType::Withered, false, true, false) => "hud/heart/withered_half",
            (HeartType::Withered, false, true, true) => "hud/heart/withered_half_blinking",
            (HeartType::Withered, true, false, false) => "hud/heart/withered_hardcore_full",
            (HeartType::Withered, true, false, true) => "hud/heart/withered_hardcore_full_blinking",
            (HeartType::Withered, true, true, false) => "hud/heart/withered_hardcore_half",
            (HeartType::Withered, true, true, true) => "hud/heart/withered_hardcore_half_blinking",
            (HeartType::Absorbing, false, false, false) => "hud/heart/absorbing_full",
            (HeartType::Absorbing, false, false, true) => "hud/heart/absorbing_full_blinking",
            (HeartType::Absorbing, false, true, false) => "hud/heart/absorbing_half",
            (HeartType::Absorbing, false, true, true) => "hud/heart/absorbing_half_blinking",
            (HeartType::Absorbing, true, false, false) => "hud/heart/absorbing_hardcore_full",
            (HeartType::Absorbing, true, false, true) => {
                "hud/heart/absorbing_hardcore_full_blinking"
            }
            (HeartType::Absorbing, true, true, false) => "hud/heart/absorbing_hardcore_half",
            (HeartType::Absorbing, true, true, true) => {
                "hud/heart/absorbing_hardcore_half_blinking"
            }
            (HeartType::Frozen, false, false, false) => "hud/heart/frozen_full",
            (HeartType::Frozen, false, false, true) => "hud/heart/frozen_full_blinking",
            (HeartType::Frozen, false, true, false) => "hud/heart/frozen_half",
            (HeartType::Frozen, false, true, true) => "hud/heart/frozen_half_blinking",
            (HeartType::Frozen, true, false, false) => "hud/heart/frozen_hardcore_full",
            (HeartType::Frozen, true, false, true) => "hud/heart/frozen_hardcore_full_blinking",
            (HeartType::Frozen, true, true, false) => "hud/heart/frozen_hardcore_half",
            (HeartType::Frozen, true, true, true) => "hud/heart/frozen_hardcore_half_blinking",
        }
    }
}
