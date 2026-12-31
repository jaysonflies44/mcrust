//! Port of `net/minecraft/world/level/levelgen/heightproviders`
//! HeightProvider family — G8, TESTED_PARTIAL. Decompiled
//! individually 2026-12-31 (ConstantHeight, UniformHeight,
//! TrapezoidHeight, BiasedToBottomHeight,
//! VeryBiasedToBottomHeight, WeightedListHeight). Sample
//! formulas and empty-range behaviour transcribed exactly
//! (warning log omitted).

use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::util::valueproviders::int_provider::int_of;
use crate::net::minecraft::world::level::levelgen::vertical_anchor::VerticalAnchor;
use crate::net::minecraft::world::level::levelgen::vertical_anchor__context::Context;
use crate::platform::json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum HeightProvider {
    Constant(VerticalAnchor),
    Uniform {
        min_inclusive: VerticalAnchor,
        max_inclusive: VerticalAnchor,
    },
    Trapezoid {
        min_inclusive: VerticalAnchor,
        max_inclusive: VerticalAnchor,
        plateau: i32,
    },
    BiasedToBottom {
        min_inclusive: VerticalAnchor,
        max_inclusive: VerticalAnchor,
        inner: i32,
    },
    VeryBiasedToBottom {
        min_inclusive: VerticalAnchor,
        max_inclusive: VerticalAnchor,
        inner: i32,
    },
    WeightedList(Vec<(HeightProvider, i32)>),
}

impl HeightProvider {
    pub fn uniform(min_inclusive: VerticalAnchor, max_inclusive: VerticalAnchor) -> HeightProvider {
        HeightProvider::Uniform {
            min_inclusive,
            max_inclusive,
        }
    }

    pub fn sample(&self, random: &mut dyn RandomSource, context: Context) -> i32 {
        match self {
            HeightProvider::Constant(value) => value.resolve_y(context),
            HeightProvider::Uniform {
                min_inclusive,
                max_inclusive,
            } => {
                let min = min_inclusive.resolve_y(context);
                let max = max_inclusive.resolve_y(context);
                if min > max {
                    min
                } else {
                    mth::random_between_inclusive(random, min, max)
                }
            }
            HeightProvider::Trapezoid {
                min_inclusive,
                max_inclusive,
                plateau,
            } => {
                let min = min_inclusive.resolve_y(context);
                let max = max_inclusive.resolve_y(context);
                if min > max {
                    return min;
                }
                let range = max - min;
                if *plateau >= range {
                    return mth::random_between_inclusive(random, min, max);
                }
                let plateau_start = (range - plateau) / 2;
                let plateau_end = range - plateau_start;
                min + mth::random_between_inclusive(random, 0, plateau_end)
                    + mth::random_between_inclusive(random, 0, plateau_start)
            }
            HeightProvider::BiasedToBottom {
                min_inclusive,
                max_inclusive,
                inner,
            } => {
                let min = min_inclusive.resolve_y(context);
                let max = max_inclusive.resolve_y(context);
                if max - min - inner < 0 {
                    min
                } else {
                    let limit = random.next_int_bound(max - min - inner + 1);
                    random.next_int_bound(limit + inner) + min
                }
            }
            HeightProvider::VeryBiasedToBottom {
                min_inclusive,
                max_inclusive,
                inner,
            } => {
                let min = min_inclusive.resolve_y(context);
                let max = max_inclusive.resolve_y(context);
                if max - min - inner < 0 {
                    min
                } else {
                    let upper_inclusive = mth::next_int(random, min + inner, max);
                    let biased_upper_inclusive = mth::next_int(random, min, upper_inclusive - 1);
                    mth::next_int(random, min, biased_upper_inclusive - 1 + inner)
                }
            }
            HeightProvider::WeightedList(entries) => {
                let total_weight: i32 = entries.iter().map(|(_, weight)| *weight).sum();
                let mut selection = random.next_int_bound(total_weight);
                for (provider, weight) in entries {
                    if selection < *weight {
                        return provider.sample(random, context);
                    }
                    selection -= weight;
                }
                entries
                    .last()
                    .expect("weighted list has entries")
                    .0
                    .sample(random, context)
            }
        }
    }

    pub fn from_json(value: &Value) -> Result<HeightProvider, String> {
        let kind = value
            .get("type")
            .and_then(Value::as_str)
            .ok_or("height provider missing type")?;
        let anchor = |name: &str| -> Result<VerticalAnchor, String> {
            anchor_from_json(
                value
                    .get(name)
                    .ok_or_else(|| format!("{kind} missing {name}"))?,
            )
        };
        match kind {
            "minecraft:constant" => Ok(HeightProvider::Constant(anchor("value")?)),
            "minecraft:uniform" => Ok(HeightProvider::uniform(
                anchor("min_inclusive")?,
                anchor("max_inclusive")?,
            )),
            "minecraft:trapezoid" => Ok(HeightProvider::Trapezoid {
                min_inclusive: anchor("min_inclusive")?,
                max_inclusive: anchor("max_inclusive")?,
                plateau: value.get("plateau").map(int_of).transpose()?.unwrap_or(0),
            }),
            "minecraft:biased_to_bottom" => Ok(HeightProvider::BiasedToBottom {
                min_inclusive: anchor("min_inclusive")?,
                max_inclusive: anchor("max_inclusive")?,
                inner: value.get("inner").map(int_of).transpose()?.unwrap_or(1),
            }),
            "minecraft:very_biased_to_bottom" => Ok(HeightProvider::VeryBiasedToBottom {
                min_inclusive: anchor("min_inclusive")?,
                max_inclusive: anchor("max_inclusive")?,
                inner: value.get("inner").map(int_of).transpose()?.unwrap_or(1),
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
                    entries.push((HeightProvider::from_json(data)?, weight));
                }
                Ok(HeightProvider::WeightedList(entries))
            }
            other => Err(format!("unknown height provider type {other}")),
        }
    }
}

/// VerticalAnchor JSON: {"absolute": y} | {"above_bottom": n} |
/// {"below_top": n} | {"relative_to_sea_level": n}.
pub fn anchor_from_json(value: &Value) -> Result<VerticalAnchor, String> {
    if let Some(offset) = value.get("absolute") {
        Ok(VerticalAnchor::absolute(int_of(offset)?))
    } else if let Some(offset) = value.get("above_bottom") {
        Ok(VerticalAnchor::above_bottom(int_of(offset)?))
    } else if let Some(offset) = value.get("below_top") {
        Ok(VerticalAnchor::below_top(int_of(offset)?))
    } else if let Some(offset) = value.get("relative_to_sea_level") {
        Ok(VerticalAnchor::relative_to_sea_level(int_of(offset)?))
    } else {
        Err("unknown vertical anchor form".to_string())
    }
}
