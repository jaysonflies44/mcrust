//! Port of `net/minecraft/world/level/levelgen/NoiseSettings` —
//! C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30. `clampToHeightAccessor` realised
//! over (min_y, max_y) since LevelHeightAccessor is not ported yet.

use crate::net::minecraft::world::level::dimension::dimension_type::DimensionType;
use crate::platform::json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoiseSettings {
    pub min_y: i32,
    pub height: i32,
}

impl NoiseSettings {
    pub const OVERWORLD_NOISE_SETTINGS: NoiseSettings = NoiseSettings {
        min_y: -64,
        height: 384,
    };
    pub const NETHER_NOISE_SETTINGS: NoiseSettings = NoiseSettings {
        min_y: 0,
        height: 128,
    };
    pub const END_NOISE_SETTINGS: NoiseSettings = NoiseSettings {
        min_y: 0,
        height: 128,
    };
    pub const CAVES_NOISE_SETTINGS: NoiseSettings = NoiseSettings {
        min_y: -64,
        height: 192,
    };
    pub const FLOATING_ISLANDS_NOISE_SETTINGS: NoiseSettings = NoiseSettings {
        min_y: 0,
        height: 256,
    };

    pub fn new(min_y: i32, height: i32) -> NoiseSettings {
        NoiseSettings { min_y, height }
    }

    fn guard_y(settings: NoiseSettings) -> Result<NoiseSettings, String> {
        if settings.min_y + settings.height > DimensionType::MAX_Y + 1 {
            Err(format!(
                "min_y + height cannot be higher than: {}",
                DimensionType::MAX_Y + 1
            ))
        } else if settings.height % 16 != 0 {
            Err("height has to be a multiple of 16".to_string())
        } else if settings.min_y % 16 != 0 {
            Err("min_y has to be a multiple of 16".to_string())
        } else {
            Ok(settings)
        }
    }

    pub fn create(min_y: i32, height: i32) -> NoiseSettings {
        match NoiseSettings::guard_y(NoiseSettings::new(min_y, height)) {
            Ok(settings) => settings,
            Err(message) => panic!("IllegalStateException: {message}"),
        }
    }

    pub fn clamp_to_height_accessor(
        &self,
        accessor_min_y: i32,
        accessor_max_y: i32,
    ) -> NoiseSettings {
        let new_min_y = self.min_y.max(accessor_min_y);
        let new_height = (self.min_y + self.height).min(accessor_max_y + 1) - new_min_y;
        NoiseSettings::new(new_min_y, new_height)
    }

    /// CODEC shape: `{"min_y": int in [MIN_Y, MAX_Y], "height": int
    /// in [0, Y_SIZE]}` plus guardY validation.
    pub fn from_json(value: &Value) -> Result<NoiseSettings, String> {
        let int_field = |field: &str, min: i32, max: i32| -> Result<i32, String> {
            let raw = value
                .get(field)
                .ok_or_else(|| format!("noise settings: missing field '{field}'"))?;
            let n = match raw {
                Value::Number(n) => *n,
                _ => return Err(format!("noise settings {field}: expected a number")),
            };
            if n.fract() != 0.0 || n < min as f64 || n > max as f64 {
                return Err(format!(
                    "noise settings {field}: {n} outside [{min}, {max}]"
                ));
            }
            Ok(n as i32)
        };
        let settings = NoiseSettings::new(
            int_field("min_y", DimensionType::MIN_Y, DimensionType::MAX_Y)?,
            int_field("height", 0, DimensionType::Y_SIZE)?,
        );
        NoiseSettings::guard_y(settings)
    }
}
