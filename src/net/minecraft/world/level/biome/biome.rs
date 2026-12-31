//! Port of `net/minecraft/world/level/biome/Biome` — G8,
//! TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! 2026-12-31; data parsed at runtime from the verified client
//! JAR biome JSON (never embedded).
//!
//! Ported: climate settings (precipitation/temperature/downfall/
//! temperature modifier incl. frozen noise stack), height-
//! adjusted temperature, warmEnoughToRain/coldEnoughToSnow/
//! shouldMeltFrozenOceanIcebergSlightly, precipitation type,
//! grass/foliage/dry-foliage colour selection (override or
//! colormap index from clamped temperature/downfall; the
//! colormap pixels themselves are runtime JAR textures read by
//! the renderer), generation settings, sky/fog environment
//! attributes. Deferred: mob spawn settings, ambient
//! particles/sounds/music, temperature cache (pure memoisation,
//! values identical), shouldFreeze/shouldSnow world queries
//! (the decision logic lives in SnowAndFreezeFeature against
//! the starter palette; fluids/ice/snow-layer omitted-counted).

use super::biome_generation_settings::BiomeGenerationSettings;
use super::biome_special_effects::{BiomeSpecialEffects, GrassColorModifier};
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;
use crate::net::minecraft::world::level::levelgen::synth::noise_stack::NoiseStack;
use crate::net::minecraft::world::level::levelgen::synth::simplex_noise::SimplexNoise;
use crate::net::minecraft::world::level::levelgen::worldgen_random::WorldgenRandom;
use crate::platform::json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Precipitation {
    None,
    Rain,
    Snow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemperatureModifier {
    None,
    Frozen,
}

impl TemperatureModifier {
    pub fn modify_temperature(&self, pos: BlockPos, base_temperature: f32) -> f32 {
        match self {
            TemperatureModifier::None => base_temperature,
            TemperatureModifier::Frozen => {
                let large =
                    frozen_temperature_noise(pos.get_x() as f64 * 0.05, pos.get_z() as f64 * 0.05)
                        as f64
                        * 7.0;
                let edge = biome_info_noise(pos.get_x() as f64 * 0.2, pos.get_z() as f64 * 0.2);
                if large + edge < 0.3 {
                    let small =
                        biome_info_noise(pos.get_x() as f64 * 0.09, pos.get_z() as f64 * 0.09);
                    if small < 0.8 {
                        return 0.2;
                    }
                }
                base_temperature
            }
        }
    }
}

thread_local! {
    static TEMPERATURE_NOISE: SimplexNoise = {
        let mut random = WorldgenRandom::new(Box::new(LegacyRandomSource::new(1234)));
        SimplexNoise::with_discard_noise_offset(&mut random, true)
    };
    static BIOME_INFO_NOISE: SimplexNoise = {
        let mut random = WorldgenRandom::new(Box::new(LegacyRandomSource::new(2345)));
        SimplexNoise::with_discard_noise_offset(&mut random, true)
    };
    static FROZEN_TEMPERATURE_NOISE: NoiseStack = {
        let mut random = WorldgenRandom::new(Box::new(LegacyRandomSource::new(3456)));
        let mut builder = NoiseStack::builder();
        builder.add(
            Box::new(SimplexNoise::with_discard_noise_offset(&mut random, true)),
            1.0,
            0.14285715,
        );
        builder.add(
            Box::new(SimplexNoise::with_discard_noise_offset(&mut random, true)),
            0.5,
            0.2857143,
        );
        builder.add(
            Box::new(SimplexNoise::with_discard_noise_offset(&mut random, true)),
            0.25,
            0.5714286,
        );
        builder.build()
    };
}

/// Biome.BIOME_INFO_NOISE.get(x, z) (also used by placement
/// noise counts and SurfaceExtensions).
pub fn biome_info_noise(x: f64, z: f64) -> f64 {
    BIOME_INFO_NOISE.with(|noise| noise.get_xy(x, z) as f64)
}

fn temperature_noise(x: f64, z: f64) -> f32 {
    TEMPERATURE_NOISE.with(|noise| noise.get_xy(x, z))
}

fn frozen_temperature_noise(x: f64, z: f64) -> f32 {
    FROZEN_TEMPERATURE_NOISE.with(|noise| noise.get_xy(x, z))
}

#[derive(Debug, Clone)]
pub struct Biome {
    pub id: i32,
    pub name: String,
    pub has_precipitation: bool,
    pub temperature: f32,
    pub downfall: f32,
    pub temperature_modifier: TemperatureModifier,
    pub effects: BiomeSpecialEffects,
    pub generation: BiomeGenerationSettings,
    /// minecraft:visual/sky_color attribute (ARGB), if present.
    pub sky_color: Option<i32>,
    /// minecraft:visual/fog_color attribute (ARGB), if present.
    pub fog_color: Option<i32>,
    /// minecraft:visual/water_fog_color attribute, if present.
    pub water_fog_color: Option<i32>,
    /// minecraft:visual/water_fog_end_distance multiply
    /// modifier argument (G9; swamp/mangrove 0.85).
    pub water_fog_end_multiplier: Option<f64>,
}

impl Biome {
    pub fn identifier(&self) -> String {
        format!("minecraft:{}", self.name)
    }

    pub fn get_base_temperature(&self) -> f32 {
        self.temperature
    }

    fn get_height_adjusted_temperature(&self, pos: BlockPos, sea_level: i32) -> f32 {
        let adjusted = self
            .temperature_modifier
            .modify_temperature(pos, self.temperature);
        let snow_level = sea_level + 17;
        if pos.get_y() > snow_level {
            let v = temperature_noise(pos.get_x() as f64 / 8.0, pos.get_z() as f64 / 8.0) * 8.0;
            adjusted - (v + (pos.get_y() - snow_level) as f32) * 0.05 / 40.0
        } else {
            adjusted
        }
    }

    pub fn warm_enough_to_rain(&self, pos: BlockPos, sea_level: i32) -> bool {
        self.get_height_adjusted_temperature(pos, sea_level) >= 0.15
    }

    pub fn cold_enough_to_snow(&self, pos: BlockPos, sea_level: i32) -> bool {
        !self.warm_enough_to_rain(pos, sea_level)
    }

    pub fn should_melt_frozen_ocean_iceberg_slightly(&self, pos: BlockPos, sea_level: i32) -> bool {
        self.get_height_adjusted_temperature(pos, sea_level) > 0.1
    }

    pub fn get_precipitation_at(&self, pos: BlockPos, sea_level: i32) -> Precipitation {
        if !self.has_precipitation {
            Precipitation::None
        } else if self.cold_enough_to_snow(pos, sea_level) {
            Precipitation::Snow
        } else {
            Precipitation::Rain
        }
    }

    /// Colormap index inputs: clamped temperature/downfall.
    /// OG GrassColor/FoliageColor.get(temp, rain) then applies
    /// rain *= temp and indexes the 256x256 colormap; the
    /// renderer owns the pixels.
    pub fn colormap_temp_rain(&self) -> (f64, f64) {
        (
            (self.temperature as f64).clamp(0.0, 1.0),
            (self.downfall as f64).clamp(0.0, 1.0),
        )
    }

    /// Grass colour: override or colormap sample, then the
    /// grass colour modifier at (x, z).
    pub fn get_grass_color(&self, x: f64, z: f64, colormap_sample: i32) -> i32 {
        let base = self.effects.grass_color_override.unwrap_or(colormap_sample);
        self.effects.grass_color_modifier.modify_color(x, z, base)
    }

    pub fn get_foliage_color(&self, colormap_sample: i32) -> i32 {
        self.effects
            .foliage_color_override
            .unwrap_or(colormap_sample)
    }

    /// effects.water_color (FluidRenderer tint, G9).
    pub fn get_water_color(&self) -> i32 {
        self.effects.water_color
    }

    pub fn get_dry_foliage_color(&self, colormap_sample: i32) -> i32 {
        self.effects
            .dry_foliage_color_override
            .unwrap_or(colormap_sample)
    }

    /// Parse one biome JSON document (JAR data) for biome `id`.
    pub fn from_json(id: i32, name: &str, root: &Value) -> Result<Biome, String> {
        let err = |what: &str| format!("biome {name}: missing/invalid {what}");
        let has_precipitation = root
            .get("has_precipitation")
            .and_then(Value::as_bool)
            .ok_or_else(|| err("has_precipitation"))?;
        let temperature = number(root.get("temperature")).ok_or_else(|| err("temperature"))?;
        let downfall = number(root.get("downfall")).ok_or_else(|| err("downfall"))?;
        let temperature_modifier = match root.get("temperature_modifier").and_then(Value::as_str) {
            None | Some("none") => TemperatureModifier::None,
            Some("frozen") => TemperatureModifier::Frozen,
            Some(other) => return Err(format!("biome {name}: temperature_modifier {other}")),
        };
        let effects_json = root.get("effects").ok_or_else(|| err("effects"))?;
        let effects = BiomeSpecialEffects {
            water_color: color(effects_json.get("water_color"))
                .ok_or_else(|| err("effects.water_color"))?,
            grass_color_override: color(effects_json.get("grass_color")),
            foliage_color_override: color(effects_json.get("foliage_color")),
            dry_foliage_color_override: color(effects_json.get("dry_foliage_color")),
            grass_color_modifier: match effects_json
                .get("grass_color_modifier")
                .and_then(Value::as_str)
            {
                None => GrassColorModifier::None,
                Some(name) => GrassColorModifier::from_name(name)
                    .ok_or_else(|| format!("biome {name}: grass_color_modifier {name}"))?,
            },
        };
        // HolderSet codec: single string or array of strings.
        let carvers = match root.get("carvers") {
            Some(Value::String(single)) => vec![single.clone()],
            Some(value) => value
                .as_array()
                .ok_or_else(|| err("carvers"))?
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::to_string)
                        .ok_or_else(|| err("carvers entry"))
                })
                .collect::<Result<Vec<_>, _>>()?,
            None => return Err(err("carvers")),
        };
        let features = root
            .get("features")
            .and_then(Value::as_array)
            .ok_or_else(|| err("features"))?
            .iter()
            .map(|step| {
                step.as_array()
                    .ok_or_else(|| err("features step"))?
                    .iter()
                    .map(|v| {
                        v.as_str()
                            .map(str::to_string)
                            .ok_or_else(|| err("features entry"))
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;
        let attributes = root.get("attributes");
        let attr_color = |key: &str| attributes.and_then(|a| color(a.get(key)));
        Ok(Biome {
            id,
            name: name.to_string(),
            has_precipitation,
            temperature: temperature as f32,
            downfall: downfall as f32,
            temperature_modifier,
            effects,
            generation: BiomeGenerationSettings { carvers, features },
            sky_color: attr_color("minecraft:visual/sky_color"),
            fog_color: attr_color("minecraft:visual/fog_color"),
            water_fog_color: attr_color("minecraft:visual/water_fog_color"),
            water_fog_end_multiplier: attributes
                .and_then(|a| a.get("minecraft:visual/water_fog_end_distance"))
                .and_then(|v| v.get("argument"))
                .and_then(|v| number(Some(v))),
        })
    }
}

fn number(value: Option<&Value>) -> Option<f64> {
    match value {
        Some(Value::Number(n)) => Some(*n),
        _ => None,
    }
}

/// "#rrggbb" / "#aarrggbb" attribute/effect colour -> ARGB i32
/// (opaque alpha added for 6-digit forms, as OG ARGB parsing).
fn color(value: Option<&Value>) -> Option<i32> {
    let text = value?.as_str()?;
    let hex = text.strip_prefix('#')?;
    let parsed = i64::from_str_radix(hex, 16).ok()?;
    match hex.len() {
        6 => Some((parsed as i32) | -16777216),
        8 => Some(parsed as i32),
        _ => None,
    }
}

/// All 68 biomes in registry order, parsed from JAR JSON texts
/// keyed by biome path name. Missing entries are an error —
/// never silently defaulted.
pub fn load_biomes(json_by_name: &dyn Fn(&str) -> Option<String>) -> Result<Vec<Biome>, String> {
    let mut biomes = Vec::with_capacity(super::biomes::NAMES.len());
    for (index, name) in super::biomes::NAMES.iter().enumerate() {
        let text =
            json_by_name(name).ok_or_else(|| format!("missing biome data for minecraft:{name}"))?;
        let root = crate::platform::json::parse(&text).map_err(|e| format!("biome {name}: {e}"))?;
        biomes.push(Biome::from_json(index as i32, name, &root)?);
    }
    Ok(biomes)
}
