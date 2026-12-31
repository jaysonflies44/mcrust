//! Port of `net/minecraft/world/level/biome/BiomeSpecialEffects`
//! — G8, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! Ported: water/grass/foliage/dry-foliage colour overrides and
//! the grass colour modifier (none/dark_forest/swamp) with the
//! OG modifyColor math. Sky/fog colours are environment
//! attributes in this version, not special effects (see Biome).
//! Deferred: ambient particles/sounds/music (audio/particle
//! phases).

use super::biome::biome_info_noise;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrassColorModifier {
    None,
    DarkForest,
    Swamp,
}

impl GrassColorModifier {
    pub fn from_name(name: &str) -> Option<GrassColorModifier> {
        match name {
            "none" => Some(GrassColorModifier::None),
            "dark_forest" => Some(GrassColorModifier::DarkForest),
            "swamp" => Some(GrassColorModifier::Swamp),
            _ => None,
        }
    }

    /// OG GrassColorModifier.modifyColor(x, z, baseColor).
    pub fn modify_color(&self, x: f64, z: f64, base_color: i32) -> i32 {
        match self {
            GrassColorModifier::None => base_color,
            GrassColorModifier::DarkForest => {
                // ARGB.opaque(((base & 16711422) + 2634762) >> 1)
                let mixed = ((base_color & 16711422) + 2634762) >> 1;
                mixed | -16777216
            }
            GrassColorModifier::Swamp => {
                let noise = biome_info_noise(x * 0.0225, z * 0.0225);
                if noise < -0.1 {
                    // 0xFF4C763C as signed i32.
                    -11766212
                } else {
                    // 0xFF6A7039 as signed i32.
                    -9801671
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct BiomeSpecialEffects {
    pub water_color: i32,
    pub grass_color_override: Option<i32>,
    pub foliage_color_override: Option<i32>,
    pub dry_foliage_color_override: Option<i32>,
    pub grass_color_modifier: GrassColorModifier,
}

impl Default for BiomeSpecialEffects {
    fn default() -> Self {
        BiomeSpecialEffects {
            water_color: 0x3f76e4,
            grass_color_override: None,
            foliage_color_override: None,
            dry_foliage_color_override: None,
            grass_color_modifier: GrassColorModifier::None,
        }
    }
}
