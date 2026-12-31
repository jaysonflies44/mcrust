//! Port of `net/minecraft/world/level/levelgen/placement/PlacedFeature`
//! — G8, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//! Parsed from JAR placed-feature JSON at runtime: configured
//! feature identifier + placement modifier list.

use super::placement_modifier::PlacementModifier;
use crate::platform::json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct PlacedFeature {
    /// Configured feature identifier, e.g. minecraft:trees_plains.
    pub feature: String,
    pub placement: Vec<PlacementModifier>,
}

impl PlacedFeature {
    pub fn from_json(value: &Value) -> Result<PlacedFeature, String> {
        let feature = value
            .get("feature")
            .and_then(Value::as_str)
            .ok_or("placed feature missing feature")?
            .to_string();
        let placement = value
            .get("placement")
            .and_then(Value::as_array)
            .ok_or("placed feature missing placement")?
            .iter()
            .map(PlacementModifier::from_json)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(PlacedFeature { feature, placement })
    }
}
