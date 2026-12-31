//! Port of
//! `net/minecraft/world/level/levelgen/synth/NormalNoise$Parameters` —
//! C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30.
//!
//! Codec (traced): `base_amplitude` double in [1.0E-5, 1000000.0],
//! default 1.0; `base_octave` int in [-32, 32], required;
//! `octave_count` int in [1, 32], default 1; `normalize` boolean or
//! "legacy", default ENABLED; `amplitude_modifiers` list of doubles
//! in [0.0, 1000000.0], length 0..=32, default empty. Validation:
//! non-empty amplitude_modifiers must have size == octave_count.
//! [`Parameters::from_json`] is the documented codec adaptation over
//! the platform JSON parser; parameters themselves come from the JAR
//! `data/minecraft/worldgen/noise/*.json` files, never hardcoded.

use crate::net::minecraft::world::level::levelgen::synth::normal_noise__normalization::Normalization;
use crate::platform::json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct Parameters {
    pub base_amplitude: f64,
    pub base_octave: i32,
    pub octave_count: i32,
    pub normalize: Normalization,
    pub amplitude_modifiers: Vec<f64>,
}

impl Parameters {
    pub fn new(
        base_amplitude: f64,
        base_octave: i32,
        octave_count: i32,
        normalize: Normalization,
        amplitude_modifiers: Vec<f64>,
    ) -> Parameters {
        Parameters {
            base_amplitude,
            base_octave,
            octave_count,
            normalize,
            amplitude_modifiers,
        }
    }

    fn validate(&self) -> Result<(), String> {
        if !self.amplitude_modifiers.is_empty()
            && self.amplitude_modifiers.len() != self.octave_count as usize
        {
            Err(format!(
                "amplitude_modifiers had size {}, but octave_count was {}",
                self.amplitude_modifiers.len(),
                self.octave_count
            ))
        } else {
            Ok(())
        }
    }

    /// Codec adaptation: parse one `worldgen/noise/*.json` object.
    pub fn from_json(value: &Value) -> Result<Parameters, String> {
        let base_amplitude = match value.get("base_amplitude") {
            None => 1.0,
            Some(v) => {
                let n = as_f64(v, "base_amplitude")?;
                if !(1.0E-5..=1000000.0).contains(&n) {
                    return Err(format!("base_amplitude {n} outside [1.0E-5, 1000000.0]"));
                }
                n
            }
        };
        let base_octave = match value.get("base_octave") {
            None => return Err("missing required field base_octave".to_string()),
            Some(v) => {
                let n = as_i32(v, "base_octave")?;
                if !(-32..=32).contains(&n) {
                    return Err(format!("base_octave {n} outside [-32, 32]"));
                }
                n
            }
        };
        let octave_count = match value.get("octave_count") {
            None => 1,
            Some(v) => {
                let n = as_i32(v, "octave_count")?;
                if !(1..=32).contains(&n) {
                    return Err(format!("octave_count {n} outside [1, 32]"));
                }
                n
            }
        };
        let normalize = match value.get("normalize") {
            None => Normalization::Enabled,
            Some(Value::Bool(true)) => Normalization::Enabled,
            Some(Value::Bool(false)) => Normalization::Disabled,
            Some(Value::String(s)) if s == "legacy" => Normalization::Legacy,
            Some(Value::String(s)) => {
                return Err(format!("Invalid normalization type: {s}"));
            }
            Some(_) => return Err("normalize must be a boolean or \"legacy\"".to_string()),
        };
        let amplitude_modifiers = match value.get("amplitude_modifiers") {
            None => Vec::new(),
            Some(v) => {
                let items = v
                    .as_array()
                    .ok_or_else(|| "amplitude_modifiers must be an array".to_string())?;
                if items.len() > 32 {
                    return Err(format!(
                        "amplitude_modifiers length {} outside [0, 32]",
                        items.len()
                    ));
                }
                let mut modifiers = Vec::with_capacity(items.len());
                for item in items {
                    let n = as_f64(item, "amplitude_modifiers[]")?;
                    if !(0.0..=1000000.0).contains(&n) {
                        return Err(format!(
                            "amplitude_modifiers value {n} outside [0.0, 1000000.0]"
                        ));
                    }
                    modifiers.push(n);
                }
                modifiers
            }
        };
        let parameters = Parameters::new(
            base_amplitude,
            base_octave,
            octave_count,
            normalize,
            amplitude_modifiers,
        );
        parameters.validate()?;
        Ok(parameters)
    }
}

fn as_f64(value: &Value, field: &str) -> Result<f64, String> {
    match value {
        Value::Number(n) => Ok(*n),
        _ => Err(format!("{field} must be a number")),
    }
}

fn as_i32(value: &Value, field: &str) -> Result<i32, String> {
    match value {
        Value::Number(n) if n.fract() == 0.0 && *n >= i32::MIN as f64 && *n <= i32::MAX as f64 => {
            Ok(*n as i32)
        }
        _ => Err(format!("{field} must be an integer")),
    }
}
