//! Port of `net/minecraft/world/level/levelgen/NoiseGeneratorSettings`
//! — C3a subset, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.
//!
//! Subset: the record fields + DIRECT_CODEC JSON shape. Adaptations:
//! `defaultFluid` (BlockState) and `materialRule`
//! (Holder<MaterialRule>) are stored as identifiers — C3a does not
//! evaluate surface/material rules (C3b). `bootstrap` (datagen
//! construction via NoiseRouterData/material rules) is deferred;
//! settings come from the JAR data JSON, whose values match the
//! bootstrap overworld settings (sea level 63, water, legacy random
//! false, aquifers present — verified in tools/evidence_c3a.py).
//! DebugFunctions/DebugFunctionEntry are stored as (name, function)
//! pairs.

use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::levelgen::aquifer__config::Config;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_functions::{
    self, DensityFunctionResolver,
};
use crate::net::minecraft::world::level::levelgen::noise_router::NoiseRouter;
use crate::net::minecraft::world::level::levelgen::noise_settings::NoiseSettings;
use crate::net::minecraft::world::level::levelgen::spawn_target_point::SpawnTargetPoint;
use crate::net::minecraft::world::level::levelgen::worldgen_random__algorithm::Algorithm;
use crate::platform::json::Value;

#[derive(Clone)]
pub struct NoiseGeneratorSettings {
    pub noise_settings: NoiseSettings,
    pub default_fluid: Identifier,
    pub noise_router: NoiseRouter,
    pub material_rule: Identifier,
    pub spawn_target: Vec<SpawnTargetPoint>,
    pub sea_level: i32,
    pub disable_mob_generation: bool,
    pub aquifers: Option<Config>,
    pub use_legacy_random_source: bool,
    pub debug_functions: Vec<(String, Rc<dyn DensityFunction>)>,
}

impl NoiseGeneratorSettings {
    pub fn get_random_source(&self) -> Algorithm {
        if self.use_legacy_random_source {
            Algorithm::Legacy
        } else {
            Algorithm::Xoroshiro
        }
    }

    /// DIRECT_CODEC shape: noise / default_fluid / noise_router /
    /// material_rule / spawn_target / sea_level /
    /// disable_mob_generation / aquifers? / legacy_random_source /
    /// debug_functions?.
    pub fn from_json(
        value: &Value,
        resolver: &dyn DensityFunctionResolver,
    ) -> Result<NoiseGeneratorSettings, String> {
        let required = |field: &str| -> Result<&Value, String> {
            value
                .get(field)
                .ok_or_else(|| format!("noise generator settings: missing field '{field}'"))
        };
        let noise_settings = NoiseSettings::from_json(required("noise")?)?;
        let default_fluid = parse_block_state_id(required("default_fluid")?)?;
        let noise_router = NoiseRouter::from_json(required("noise_router")?, resolver)?;
        let material_rule = parse_identifier(required("material_rule")?, "material_rule")?;
        let spawn_target_value = required("spawn_target")?
            .as_array()
            .ok_or_else(|| "spawn_target: expected an array".to_string())?;
        let mut spawn_target = Vec::with_capacity(spawn_target_value.len());
        for point in spawn_target_value {
            spawn_target.push(SpawnTargetPoint::from_json(point)?);
        }
        let sea_level = match required("sea_level")? {
            Value::Number(n) if n.fract() == 0.0 => *n as i32,
            _ => return Err("sea_level: expected an int".to_string()),
        };
        let disable_mob_generation = required("disable_mob_generation")?
            .as_bool()
            .ok_or_else(|| "disable_mob_generation: expected a bool".to_string())?;
        let aquifers = match value.get("aquifers") {
            Some(aquifers_value) => Some(Config::from_json(aquifers_value, resolver)?),
            None => None,
        };
        let use_legacy_random_source = required("legacy_random_source")?
            .as_bool()
            .ok_or_else(|| "legacy_random_source: expected a bool".to_string())?;
        let mut debug_functions = Vec::new();
        if let Some(debug_value) = value.get("debug_functions") {
            let entries = debug_value
                .as_array()
                .ok_or_else(|| "debug_functions: expected an array".to_string())?;
            for entry in entries {
                let name = entry
                    .get("label")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "debug_functions entry: missing 'label'".to_string())?
                    .to_string();
                let function_value = entry
                    .get("function")
                    .ok_or_else(|| "debug_functions entry: missing 'function'".to_string())?;
                debug_functions.push((
                    name,
                    density_functions::from_json(function_value, resolver)?,
                ));
            }
        }
        Ok(NoiseGeneratorSettings {
            noise_settings,
            default_fluid,
            noise_router,
            material_rule,
            spawn_target,
            sea_level,
            disable_mob_generation,
            aquifers,
            use_legacy_random_source,
            debug_functions,
        })
    }
}

fn parse_identifier(value: &Value, what: &str) -> Result<Identifier, String> {
    value
        .as_str()
        .map(Identifier::parse)
        .ok_or_else(|| format!("{what}: expected a string identifier"))
}

/// BlockState codec shape: a bare block id string, or
/// `{"Name": "minecraft:water", "Properties": {...}}`. Only the block
/// id is stored in C3a.
fn parse_block_state_id(value: &Value) -> Result<Identifier, String> {
    match value {
        Value::String(_) => parse_identifier(value, "default_fluid"),
        Value::Object(_) => {
            let name = value
                .get("Name")
                .ok_or_else(|| "default_fluid: missing 'Name'".to_string())?;
            parse_identifier(name, "default_fluid Name")
        }
        _ => Err("default_fluid: expected a string or object".to_string()),
    }
}
