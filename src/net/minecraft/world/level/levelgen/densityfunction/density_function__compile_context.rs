//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/DensityFunction$CompileContext`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30.
//!
//! Adaptations: `createNoiseSampler(Holder<NormalNoise>)` takes the
//! noise identifier + parameters (no Holder registry yet);
//! `upscalerCache()` is deferred (coefficient tables are computed at
//! compile time, value-identical). `compile` is the documented
//! sharing hook: OG's DensityFunctionCompiler memoises compiled
//! samplers and deduplicates cache inputs, so compiling the same
//! function object twice yields shared sampler state; the default
//! here compiles fresh and RandomState$1 overrides with memoisation.

use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;
use crate::net::minecraft::world::level::levelgen::vertical_anchor__context::Context;

pub trait CompileContext {
    fn create_noise_sampler(
        &self,
        noise_id: &Identifier,
        parameters: &NormalNoise,
    ) -> Rc<dyn Noise>;
    fn create_random(&self, seed: &Identifier) -> Box<dyn RandomSource>;
    fn create_end_island_random(&self) -> Box<dyn RandomSource>;
    fn vertical_anchors(&self) -> Context;

    /// Compile a child function, sharing sampler state where the
    /// context memoises (see module docs). Implementations that do
    /// not memoise return `function.compile_sampler(self)`.
    fn compile(&self, function: &Rc<dyn DensityFunction>) -> Rc<dyn DensitySampler>;
}
