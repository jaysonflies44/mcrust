//! Port of `net/minecraft/world/level/biome/BiomeGenerationSettings`
//! — G8, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! Ported: carver list (in biome JSON order — index feeds the
//! carver seed) and placed-feature lists per GenerationStep.
//! Deferred: feature index caches built by FeatureSorter (the
//! sorter computes its own), structure/mob settings live on
//! Biome/MobSpawnSettings (not generation).

#[derive(Debug, Clone, Default)]
pub struct BiomeGenerationSettings {
    /// Carver identifiers, biome JSON order.
    pub carvers: Vec<String>,
    /// Placed-feature identifiers per generation step (11 steps).
    pub features: Vec<Vec<String>>,
}

impl BiomeGenerationSettings {
    pub fn carvers(&self) -> &[String] {
        &self.carvers
    }

    pub fn features(&self) -> &[Vec<String>] {
        &self.features
    }

    pub fn has_feature(&self, placed_feature: &str) -> bool {
        self.features
            .iter()
            .any(|step| step.iter().any(|f| f == placed_feature))
    }
}
