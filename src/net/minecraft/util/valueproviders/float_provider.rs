//! Port of `net/minecraft/util/valueproviders` FloatProvider
//! family — G8, TESTED_PARTIAL. Decompiled individually
//! 2026-12-31 (ConstantFloat, UniformFloat, TrapezoidFloat,
//! ClampedNormalFloat). Sample formulas transcribed exactly.

use super::int_provider::float_of;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::platform::json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum FloatProvider {
    Constant(f32),
    Uniform {
        min: f32,
        max: f32,
    },
    Trapezoid {
        min: f32,
        max: f32,
        plateau: f32,
    },
    ClampedNormal {
        mean: f32,
        deviation: f32,
        min: f32,
        max: f32,
    },
}

impl FloatProvider {
    pub fn constant(value: f32) -> FloatProvider {
        FloatProvider::Constant(value)
    }

    pub fn uniform(min: f32, max: f32) -> FloatProvider {
        FloatProvider::Uniform { min, max }
    }

    pub fn sample(&self, random: &mut dyn RandomSource) -> f32 {
        match self {
            FloatProvider::Constant(value) => *value,
            FloatProvider::Uniform { min, max } => mth::random_between(random, *min, *max),
            FloatProvider::Trapezoid { min, max, plateau } => {
                let range = max - min;
                let plateau_start = (range - plateau) / 2.0;
                let plateau_end = range - plateau_start;
                min + random.next_float() * plateau_end + random.next_float() * plateau_start
            }
            FloatProvider::ClampedNormal {
                mean,
                deviation,
                min,
                max,
            } => mth::normal(random, *mean, *deviation).clamp(*min, *max),
        }
    }

    pub fn from_json(value: &Value) -> Result<FloatProvider, String> {
        match value {
            Value::Number(_) => Ok(FloatProvider::Constant(float_of(value)?)),
            Value::Object(_) => {
                let kind = value
                    .get("type")
                    .and_then(Value::as_str)
                    .ok_or("float provider missing type")?;
                let field = |name: &str| -> Result<f32, String> {
                    value
                        .get(name)
                        .map(float_of)
                        .transpose()?
                        .ok_or_else(|| format!("float provider {kind} missing {name}"))
                };
                match kind {
                    "minecraft:constant" => Ok(FloatProvider::Constant(field("value")?)),
                    "minecraft:uniform" => Ok(FloatProvider::uniform(
                        field("min_inclusive")?,
                        field("max_exclusive")?,
                    )),
                    "minecraft:trapezoid" => Ok(FloatProvider::Trapezoid {
                        min: field("min")?,
                        max: field("max")?,
                        plateau: field("plateau")?,
                    }),
                    "minecraft:clamped_normal" => Ok(FloatProvider::ClampedNormal {
                        mean: field("mean")?,
                        deviation: field("deviation")?,
                        min: field("min")?,
                        max: field("max")?,
                    }),
                    other => Err(format!("unknown float provider type {other}")),
                }
            }
            _ => Err("float provider must be number or object".to_string()),
        }
    }
}
