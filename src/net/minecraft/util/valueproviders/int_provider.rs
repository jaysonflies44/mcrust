//! Port of `net/minecraft/util/valueproviders` IntProvider
//! family — G8, TESTED_PARTIAL. Decompiled individually
//! 2026-12-31 (ConstantInt, UniformInt, TrapezoidInt,
//! BiasedToBottomInt, VeryBiasedToBottomInt, ClampedInt,
//! ClampedNormalInt, WeightedListInt). Sample formulas and RNG
//! consumption transcribed exactly; JSON forms are the JAR
//! placed-feature shapes (bare int = constant).

use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::platform::json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum IntProvider {
    Constant(i32),
    Uniform {
        min_inclusive: i32,
        max_inclusive: i32,
    },
    Trapezoid {
        min_inclusive: i32,
        max_inclusive: i32,
        plateau: i32,
    },
    BiasedToBottom {
        min_inclusive: i32,
        max_inclusive: i32,
    },
    VeryBiasedToBottom {
        min_inclusive: i32,
        max_inclusive: i32,
    },
    Clamped {
        source: Box<IntProvider>,
        min_inclusive: i32,
        max_inclusive: i32,
    },
    ClampedNormal {
        mean: f32,
        deviation: f32,
        min_inclusive: i32,
        max_inclusive: i32,
    },
    WeightedList(Vec<(IntProvider, i32)>),
}

impl IntProvider {
    pub fn constant(value: i32) -> IntProvider {
        IntProvider::Constant(value)
    }

    pub fn uniform(min_inclusive: i32, max_inclusive: i32) -> IntProvider {
        IntProvider::Uniform {
            min_inclusive,
            max_inclusive,
        }
    }

    pub fn trapezoid(min_inclusive: i32, max_inclusive: i32, plateau: i32) -> IntProvider {
        IntProvider::Trapezoid {
            min_inclusive,
            max_inclusive,
            plateau,
        }
    }

    /// TrapezoidInt.triangle(range).
    pub fn triangle(range: i32) -> IntProvider {
        IntProvider::trapezoid(-range, range, 0)
    }

    pub fn sample(&self, random: &mut dyn RandomSource) -> i32 {
        match self {
            IntProvider::Constant(value) => *value,
            IntProvider::Uniform {
                min_inclusive,
                max_inclusive,
            } => mth::random_between_inclusive(random, *min_inclusive, *max_inclusive),
            IntProvider::Trapezoid {
                min_inclusive,
                max_inclusive,
                plateau,
            } => {
                if *plateau == 0 && *max_inclusive == -*min_inclusive {
                    return random.next_int_bound(max_inclusive + 1)
                        - random.next_int_bound(max_inclusive + 1);
                }
                let range = max_inclusive - min_inclusive;
                if *plateau == range {
                    return mth::random_between_inclusive(random, *min_inclusive, *max_inclusive);
                }
                let plateau_start = (range - plateau) / 2;
                let plateau_end = range - plateau_start;
                min_inclusive
                    + mth::random_between_inclusive(random, 0, plateau_end)
                    + mth::random_between_inclusive(random, 0, plateau_start)
            }
            IntProvider::BiasedToBottom {
                min_inclusive,
                max_inclusive,
            } => {
                let inner = random.next_int_bound(max_inclusive - min_inclusive + 1) + 1;
                min_inclusive + random.next_int_bound(inner)
            }
            IntProvider::VeryBiasedToBottom {
                min_inclusive,
                max_inclusive,
            } => {
                let inner = random.next_int_bound(max_inclusive - min_inclusive + 1) + 1;
                let middle = random.next_int_bound(inner) + 1;
                min_inclusive + random.next_int_bound(middle)
            }
            IntProvider::Clamped {
                source,
                min_inclusive,
                max_inclusive,
            } => source.sample(random).clamp(*min_inclusive, *max_inclusive),
            IntProvider::ClampedNormal {
                mean,
                deviation,
                min_inclusive,
                max_inclusive,
            } => mth::normal(random, *mean, *deviation)
                .clamp(*min_inclusive as f32, *max_inclusive as f32) as i32,
            IntProvider::WeightedList(entries) => {
                let total_weight: i32 = entries.iter().map(|(_, weight)| *weight).sum();
                let mut selection = random.next_int_bound(total_weight);
                for (provider, weight) in entries {
                    if selection < *weight {
                        return provider.sample(random);
                    }
                    selection -= weight;
                }
                entries
                    .last()
                    .expect("weighted list has entries")
                    .0
                    .sample(random)
            }
        }
    }

    pub fn min_inclusive(&self) -> i32 {
        match self {
            IntProvider::Constant(value) => *value,
            IntProvider::Uniform { min_inclusive, .. }
            | IntProvider::Trapezoid { min_inclusive, .. }
            | IntProvider::BiasedToBottom { min_inclusive, .. }
            | IntProvider::VeryBiasedToBottom { min_inclusive, .. }
            | IntProvider::ClampedNormal { min_inclusive, .. } => *min_inclusive,
            IntProvider::Clamped {
                source,
                min_inclusive,
                ..
            } => (*min_inclusive).max(source.min_inclusive()),
            IntProvider::WeightedList(entries) => entries
                .iter()
                .map(|(provider, _)| provider.min_inclusive())
                .min()
                .unwrap_or(0),
        }
    }

    pub fn max_inclusive(&self) -> i32 {
        match self {
            IntProvider::Constant(value) => *value,
            IntProvider::Uniform { max_inclusive, .. }
            | IntProvider::Trapezoid { max_inclusive, .. }
            | IntProvider::BiasedToBottom { max_inclusive, .. }
            | IntProvider::VeryBiasedToBottom { max_inclusive, .. }
            | IntProvider::ClampedNormal { max_inclusive, .. } => *max_inclusive,
            IntProvider::Clamped {
                source,
                max_inclusive,
                ..
            } => (*max_inclusive).min(source.max_inclusive()),
            IntProvider::WeightedList(entries) => entries
                .iter()
                .map(|(provider, _)| provider.max_inclusive())
                .max()
                .unwrap_or(0),
        }
    }

    pub fn from_json(value: &Value) -> Result<IntProvider, String> {
        match value {
            Value::Number(_) => Ok(IntProvider::Constant(int_of(value)?)),
            Value::Object(_) => {
                let kind = value
                    .get("type")
                    .and_then(Value::as_str)
                    .ok_or("int provider missing type")?;
                let field = |name: &str| -> Result<i32, String> {
                    value
                        .get(name)
                        .map(int_of)
                        .transpose()?
                        .ok_or_else(|| format!("int provider {kind} missing {name}"))
                };
                match kind {
                    "minecraft:constant" => Ok(IntProvider::Constant(field("value")?)),
                    "minecraft:uniform" => Ok(IntProvider::uniform(
                        field("min_inclusive")?,
                        field("max_inclusive")?,
                    )),
                    "minecraft:trapezoid" => Ok(IntProvider::trapezoid(
                        field("min")?,
                        field("max")?,
                        field("plateau")?,
                    )),
                    "minecraft:biased_to_bottom" => Ok(IntProvider::BiasedToBottom {
                        min_inclusive: field("min_inclusive")?,
                        max_inclusive: field("max_inclusive")?,
                    }),
                    "minecraft:very_biased_to_bottom" => Ok(IntProvider::VeryBiasedToBottom {
                        min_inclusive: field("min_inclusive")?,
                        max_inclusive: field("max_inclusive")?,
                    }),
                    "minecraft:clamped" => Ok(IntProvider::Clamped {
                        source: Box::new(IntProvider::from_json(
                            value.get("source").ok_or("clamped missing source")?,
                        )?),
                        min_inclusive: field("min_inclusive")?,
                        max_inclusive: field("max_inclusive")?,
                    }),
                    "minecraft:clamped_normal" => Ok(IntProvider::ClampedNormal {
                        mean: float_of(value.get("mean").ok_or("clamped_normal mean")?)?,
                        deviation: float_of(
                            value.get("deviation").ok_or("clamped_normal deviation")?,
                        )?,
                        min_inclusive: field("min_inclusive")?,
                        max_inclusive: field("max_inclusive")?,
                    }),
                    "minecraft:weighted_list" => {
                        let distribution = value
                            .get("distribution")
                            .and_then(Value::as_array)
                            .ok_or("weighted_list missing distribution")?;
                        let mut entries = Vec::new();
                        for entry in distribution {
                            let data = entry.get("data").ok_or("weighted entry missing data")?;
                            let weight = entry
                                .get("weight")
                                .map(int_of)
                                .transpose()?
                                .ok_or("weighted entry missing weight")?;
                            entries.push((IntProvider::from_json(data)?, weight));
                        }
                        Ok(IntProvider::WeightedList(entries))
                    }
                    other => Err(format!("unknown int provider type {other}")),
                }
            }
            _ => Err("int provider must be number or object".to_string()),
        }
    }
}

pub fn int_of(value: &Value) -> Result<i32, String> {
    match value {
        Value::Number(n) => Ok(*n as i32),
        _ => Err("expected number".to_string()),
    }
}

pub fn float_of(value: &Value) -> Result<f32, String> {
    match value {
        Value::Number(n) => Ok(*n as f32),
        _ => Err("expected number".to_string()),
    }
}

pub fn double_of(value: &Value) -> Result<f64, String> {
    match value {
        Value::Number(n) => Ok(*n),
        _ => Err("expected number".to_string()),
    }
}
