//! Port of `net/minecraft/world/level/levelgen/SpawnTargetPoint` —
//! C3a settings parse, C3b `sampleFitness`, TESTED_PARTIAL.
//! Decompiled individually + bytecode-checked 2026-12-30.
//!
//! Adaptation: the parameter map keys are density-function
//! identifiers (OG Holder<DensityFunction>) stored in JSON order;
//! `sample_fitness` resolves each identifier through a caller
//! closure (the datapack registry in OG). Parameter bounds are
//! quantised at parse time exactly as the Climate.Parameter codec
//! does (`quantizeCoord` on each float bound; codec float range
//! [-2, 2] validated).

use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::biome::climate::Climate;
use crate::net::minecraft::world::level::biome::climate__parameter::Parameter;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler_set::DensitySamplerSet;
use crate::platform::json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct SpawnTargetPoint {
    pub parameters: Vec<(Identifier, Parameter)>,
}

impl SpawnTargetPoint {
    pub fn new(parameters: Vec<(Identifier, Parameter)>) -> SpawnTargetPoint {
        SpawnTargetPoint { parameters }
    }

    /// `sampleFitness(DensitySamplerSet, blockX, blockY, blockZ)`:
    /// sum over parameters of square(distance(quantizeCoord(sample))).
    pub fn sample_fitness(
        &self,
        samplers: &dyn DensitySamplerSet,
        resolve: &dyn Fn(&Identifier) -> Rc<dyn DensityFunction>,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> i64 {
        let mut fitness: i64 = 0;
        for (function_id, parameter) in &self.parameters {
            let function = resolve(function_id);
            let value = Climate::quantize_coord(
                samplers.sample_value(&function, block_x, block_y, block_z),
            );
            fitness += mth::square_i64(parameter.distance(value));
        }
        fitness
    }

    /// CODEC shape: an unbounded map from density-function reference
    /// to a Climate.Parameter `[min, max]` pair.
    pub fn from_json(value: &Value) -> Result<SpawnTargetPoint, String> {
        let members = value
            .as_object()
            .ok_or_else(|| "spawn_target point: expected an object".to_string())?;
        let mut parameters = Vec::with_capacity(members.len());
        for (key, parameter) in members {
            let range = parameter
                .as_array()
                .ok_or_else(|| format!("spawn_target '{key}': expected [min, max]"))?;
            if range.len() != 2 {
                return Err(format!("spawn_target '{key}': expected [min, max]"));
            }
            let bound = |v: &Value| -> Result<f32, String> {
                match v {
                    Value::Number(n) => {
                        let value = *n as f32;
                        if !(-2.0..=2.0).contains(&value) {
                            return Err(format!(
                                "spawn_target '{key}': bound {value} outside codec float range [-2, 2]"
                            ));
                        }
                        Ok(value)
                    }
                    _ => Err(format!("spawn_target '{key}': bounds must be numbers")),
                }
            };
            let (min, max) = (bound(&range[0])?, bound(&range[1])?);
            if min > max {
                return Err(format!(
                    "spawn_target '{key}': Cannon construct interval, min > max ({min} > {max})"
                ));
            }
            parameters.push((
                Identifier::parse(key),
                Parameter::new(Climate::quantize_coord(min), Climate::quantize_coord(max)),
            ));
        }
        Ok(SpawnTargetPoint::new(parameters))
    }
}
