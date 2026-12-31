//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/SamplerContext`
//! — C3a subset, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.
//!
//! Subset: cache enablement only. The `ContextMap userFields`
//! (blender alpha/offset, beardifier, blender) and the density
//! buffer arena are deferred: in a non-blended local world with no
//! structure beard, `getField` returns null and the context-bound
//! samplers use their fallbacks (blend_alpha 1.0, blend_offset 0.0,
//! beardifier 0.0; blend_density identity) — traced in
//! SimpleDensityFunction / BlendDensityFunction$Sampler.
//! `sampleValueCached`'s single-entry point cache is realised inside
//! CachingDensitySampler; the volume-buffer cache path is deferred
//! with sampleVolume. `SamplerContext$Builder`/`$CacheCell` deferred.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SamplerContext {
    caches_enabled: bool,
}

impl SamplerContext {
    /// `EMPTY_UNCACHED = new SamplerContext(ContextMap.EMPTY,
    /// DensityBufferArena.GLOBAL, false)`
    pub const EMPTY_UNCACHED: SamplerContext = SamplerContext {
        caches_enabled: false,
    };

    /// A context with caches enabled (Builder default path in OG
    /// chunk generation; exact builder fields deferred).
    pub fn with_caches() -> SamplerContext {
        SamplerContext {
            caches_enabled: true,
        }
    }

    pub fn caches_enabled(&self) -> bool {
        self.caches_enabled
    }

    /// `clearCaches()` — cache cells live in the samplers in this
    /// port, so there is nothing to clear here (documented
    /// adaptation; values are unaffected).
    pub fn clear_caches(&self) {}
}
