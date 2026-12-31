//! Port of `net/minecraft/world/level/levelgen/material/MaterialRules`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.
//!
//! OG class is the registry of built-in rule/condition types; the
//! codec dispatch is realised here as the JSON loader for
//! `data/minecraft/worldgen/material_rule/**` and
//! `material_condition/**`: a string is a registry reference
//! (HolderHolder), an object dispatches on `type` exactly as the
//! DIRECT_CODEC. Temperature type is recognised but its compile is
//! deferred (see TemperatureCondition).

use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_functions::{
    self, DensityFunctionResolver,
};
use crate::net::minecraft::world::level::levelgen::material::condition::above_preliminary_surface_condition::AbovePreliminarySurfaceCondition;
use crate::net::minecraft::world::level::levelgen::material::condition::biome_condition::BiomeCondition;
use crate::net::minecraft::world::level::levelgen::material::condition::hole_condition::HoleCondition;
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition__holder_holder::HolderHolder as ConditionHolderHolder;
use crate::net::minecraft::world::level::levelgen::material::condition::noise_threshold_condition::NoiseThresholdCondition;
use crate::net::minecraft::world::level::levelgen::material::condition::not_condition::NotCondition;
use crate::net::minecraft::world::level::levelgen::material::condition::steep_condition::SteepCondition;
use crate::net::minecraft::world::level::levelgen::material::condition::stone_depth_condition::StoneDepthCondition;
use crate::net::minecraft::world::level::levelgen::material::condition::temperature_condition::TemperatureCondition;
use crate::net::minecraft::world::level::levelgen::material::condition::vertical_gradient_condition::VerticalGradientCondition;
use crate::net::minecraft::world::level::levelgen::material::condition::water_condition::WaterCondition;
use crate::net::minecraft::world::level::levelgen::material::condition::y_condition::YCondition;
use crate::net::minecraft::world::level::levelgen::material::rule::bandlands_rule::BandlandsRule;
use crate::net::minecraft::world::level::levelgen::material::rule::block_rule::{BlockRule, MaterialBlockState};
use crate::net::minecraft::world::level::levelgen::material::rule::condition_rule::ConditionRule;
use crate::net::minecraft::world::level::levelgen::material::rule::material_rule::MaterialRule;
use crate::net::minecraft::world::level::levelgen::material::rule::material_rule__holder_holder::HolderHolder as RuleHolderHolder;
use crate::net::minecraft::world::level::levelgen::material::rule::ore_vein_rule::OreVeinRule;
use crate::net::minecraft::world::level::levelgen::material::rule::sequence_rule::SequenceRule;
use crate::net::minecraft::world::level::levelgen::placement::cave_surface::CaveSurface;
use crate::platform::json::Value;

/// Registry access for material rule/condition references; density
/// functions resolve through the C3a resolver.
pub trait MaterialResolver: DensityFunctionResolver {
    fn resolve_rule(&self, id: &Identifier) -> Result<Rc<dyn MaterialRule>, String>;
    fn resolve_condition(&self, id: &Identifier) -> Result<Rc<dyn MaterialCondition>, String>;
}

fn required<'a>(value: &'a Value, field: &str, what: &str) -> Result<&'a Value, String> {
    value
        .get(field)
        .ok_or_else(|| format!("{what}: missing field '{field}'"))
}

fn as_i32(value: &Value, what: &str) -> Result<i32, String> {
    match value {
        Value::Number(n) if n.is_finite() && n.fract() == 0.0 => Ok(*n as i32),
        _ => Err(format!("{what}: expected an integer")),
    }
}

fn as_f64(value: &Value, what: &str) -> Result<f64, String> {
    match value {
        Value::Number(n) => Ok(*n),
        _ => Err(format!("{what}: expected a number")),
    }
}

fn as_bool(value: &Value, what: &str) -> Result<bool, String> {
    value
        .as_bool()
        .ok_or_else(|| format!("{what}: expected a boolean"))
}

fn type_id(value: &Value, what: &str) -> Result<Identifier, String> {
    let raw = required(value, "type", what)?
        .as_str()
        .ok_or_else(|| format!("{what}: 'type' must be a string"))?;
    Ok(Identifier::parse(raw))
}

pub fn rule_from_json(
    value: &Value,
    resolver: &dyn MaterialResolver,
) -> Result<Rc<dyn MaterialRule>, String> {
    if let Some(reference) = value.as_str() {
        let id = Identifier::parse(reference);
        let holder = resolver.resolve_rule(&id)?;
        return Ok(Rc::new(RuleHolderHolder::new(id, holder)));
    }
    let id = type_id(value, "material rule")?;
    match id.get_path() {
        "block" => Ok(Rc::new(BlockRule::new(MaterialBlockState::from_json(
            required(value, "result_state", "block rule")?,
        )?))),
        "bandlands" => Ok(Rc::new(BandlandsRule)),
        "sequence" => {
            let items = required(value, "sequence", "sequence rule")?
                .as_array()
                .ok_or_else(|| "sequence rule: 'sequence' must be an array".to_string())?;
            let mut sequence = Vec::new();
            for item in items {
                sequence.push(rule_from_json(item, resolver)?);
            }
            Ok(Rc::new(SequenceRule::new(sequence)))
        }
        "condition" => Ok(Rc::new(ConditionRule::new(
            condition_from_json(required(value, "if_true", "condition rule")?, resolver)?,
            rule_from_json(required(value, "then_run", "condition rule")?, resolver)?,
        ))),
        "ore_vein" => {
            let raw_ore_chance = as_f64(
                required(value, "raw_ore_chance", "ore vein rule")?,
                "ore vein raw_ore_chance",
            )? as f32;
            if !(0.0..=1.0).contains(&raw_ore_chance) {
                return Err("ore vein raw_ore_chance: outside floatRange(0, 1)".to_string());
            }
            Ok(Rc::new(OreVeinRule::new(
                MaterialBlockState::from_json(required(value, "ore_block", "ore vein rule")?)?,
                MaterialBlockState::from_json(required(value, "raw_ore_block", "ore vein rule")?)?,
                MaterialBlockState::from_json(required(value, "filler_block", "ore vein rule")?)?,
                raw_ore_chance,
                density_functions::from_json(
                    required(value, "density", "ore vein rule")?,
                    resolver,
                )?,
                density_functions::from_json(
                    required(value, "richness", "ore vein rule")?,
                    resolver,
                )?,
                density_functions::from_json(
                    required(value, "filler_gap", "ore vein rule")?,
                    resolver,
                )?,
            )))
        }
        other => Err(format!("unknown material rule type 'minecraft:{other}'")),
    }
}

pub fn condition_from_json(
    value: &Value,
    resolver: &dyn MaterialResolver,
) -> Result<Rc<dyn MaterialCondition>, String> {
    if let Some(reference) = value.as_str() {
        let id = Identifier::parse(reference);
        let holder = resolver.resolve_condition(&id)?;
        return Ok(Rc::new(ConditionHolderHolder::new(id, holder)));
    }
    let id = type_id(value, "material condition")?;
    match id.get_path() {
        "above_preliminary_surface" => Ok(Rc::new(AbovePreliminarySurfaceCondition)),
        "hole" => Ok(Rc::new(HoleCondition)),
        "steep" => Ok(Rc::new(SteepCondition)),
        "temperature" => Ok(Rc::new(TemperatureCondition)),
        "biome" => {
            let biome_is = required(value, "biome_is", "biome condition")?;
            let mut biomes = Vec::new();
            if let Some(single) = biome_is.as_str() {
                if single.starts_with('#') {
                    return Err(format!(
                        "biome condition: tag reference '{single}' deferred (no biome tags ported)"
                    ));
                }
                biomes.push(Identifier::parse(single));
            } else if let Some(list) = biome_is.as_array() {
                for item in list {
                    let name = item.as_str().ok_or_else(|| {
                        "biome condition: biome_is entries must be strings".to_string()
                    })?;
                    if name.starts_with('#') {
                        return Err(format!(
                            "biome condition: tag reference '{name}' deferred (no biome tags ported)"
                        ));
                    }
                    biomes.push(Identifier::parse(name));
                }
            } else {
                return Err("biome condition: biome_is must be a string or array".to_string());
            }
            Ok(Rc::new(BiomeCondition::new(biomes)))
        }
        "noise_threshold" => Ok(Rc::new(NoiseThresholdCondition::new(
            Identifier::parse(
                required(value, "noise", "noise threshold condition")?
                    .as_str()
                    .ok_or_else(|| {
                        "noise threshold condition: 'noise' must be a string".to_string()
                    })?,
            ),
            as_f64(
                required(value, "min_threshold", "noise threshold condition")?,
                "noise threshold min_threshold",
            )?,
            as_f64(
                required(value, "max_threshold", "noise threshold condition")?,
                "noise threshold max_threshold",
            )?,
            match value.get("is_3d") {
                Some(is_3d) => as_bool(is_3d, "noise threshold is_3d")?,
                None => false,
            },
        ))),
        "not" => Ok(Rc::new(NotCondition::new(condition_from_json(
            required(value, "invert", "not condition")?,
            resolver,
        )?))),
        "stone_depth" => {
            let surface_type_name = required(value, "surface_type", "stone depth condition")?
                .as_str()
                .ok_or_else(|| {
                    "stone depth condition: 'surface_type' must be a string".to_string()
                })?;
            let surface_type =
                CaveSurface::by_serialized_name(surface_type_name).ok_or_else(|| {
                    format!("stone depth condition: unknown surface_type '{surface_type_name}'")
                })?;
            Ok(Rc::new(StoneDepthCondition::new(
                as_i32(
                    required(value, "offset", "stone depth condition")?,
                    "stone depth offset",
                )?,
                as_bool(
                    required(value, "add_surface_depth", "stone depth condition")?,
                    "stone depth add_surface_depth",
                )?,
                as_i32(
                    required(value, "secondary_depth_range", "stone depth condition")?,
                    "stone depth secondary_depth_range",
                )?,
                surface_type,
            )))
        }
        "vertical_gradient" => Ok(Rc::new(VerticalGradientCondition::new(
            Identifier::parse(
                required(value, "random_name", "vertical gradient condition")?
                    .as_str()
                    .ok_or_else(|| {
                        "vertical gradient condition: 'random_name' must be a string".to_string()
                    })?,
            ),
            density_functions::parse_vertical_anchor(required(
                value,
                "true_at_and_below",
                "vertical gradient condition",
            )?)?,
            density_functions::parse_vertical_anchor(required(
                value,
                "false_at_and_above",
                "vertical gradient condition",
            )?)?,
        ))),
        "water" => {
            let multiplier = as_i32(
                required(value, "surface_depth_multiplier", "water condition")?,
                "water surface_depth_multiplier",
            )?;
            if !(-20..=20).contains(&multiplier) {
                return Err("water surface_depth_multiplier: outside intRange(-20, 20)".to_string());
            }
            Ok(Rc::new(WaterCondition::new(
                as_i32(
                    required(value, "offset", "water condition")?,
                    "water offset",
                )?,
                multiplier,
                as_bool(
                    required(value, "add_stone_depth", "water condition")?,
                    "water add_stone_depth",
                )?,
            )))
        }
        "y_above" => {
            let multiplier = as_i32(
                required(value, "surface_depth_multiplier", "y condition")?,
                "y surface_depth_multiplier",
            )?;
            if !(-20..=20).contains(&multiplier) {
                return Err("y surface_depth_multiplier: outside intRange(-20, 20)".to_string());
            }
            Ok(Rc::new(YCondition::new(
                density_functions::parse_vertical_anchor(required(
                    value,
                    "anchor",
                    "y condition",
                )?)?,
                multiplier,
                as_bool(
                    required(value, "add_stone_depth", "y condition")?,
                    "y add_stone_depth",
                )?,
            )))
        }
        other => Err(format!(
            "unknown material condition type 'minecraft:{other}'"
        )),
    }
}
