//! Port of `net/minecraft/world/level/levelgen/RandomState$1` (the
//! DensityFunction CompileContext) — C3a, TESTED_PARTIAL. Decompiled
//! individually (Vineflower 1.12.0) + bytecode-checked 2026-12-30.
//!
//! Exact seeding rules:
//! - nether temperature noise: legacy-nether-biome creation from
//!   `new LegacyRandomSource(seed + 0)`; nether vegetation: seed + 1.
//! - every other noise: the shared lazy instance seeded by
//!   `root.fromHashOf("minecraft:<noise>")`.
//! - `createRandom(seedId)`: legacy world + `minecraft:terrain`
//!   (BlendedNoise.NOISE_SEED) -> `new LegacyRandomSource(seed)`;
//!   otherwise `root.fromHashOf(seedId)`.
//! - end-island random: `new LegacyRandomSource(seed)`.
//!
//! The Upscaler$Cache is deferred (coefficient tables are built at
//! compile time, value-identical).
//!
//! `compile` memoises by function identity through a local cache so
//! shared subgraphs (the resolver returns one object per referenced
//! file) compile once — OG's compiler memoises top-level functions
//! by equality and deduplicates cache inputs; values are identical.
//!
//! Perf (stream D): OG DensityFunctionCompiler's
//! SLICE_UNIFORM_AXES rewrite — a compiled function whose
//! domain_axes excludes an axis is wrapped in a
//! CachingDensitySampler carrying those axes, so volume
//! sampling evaluates the sliced sub-volume once and
//! broadcasts (see caching_density_sampler.rs). Cache nodes
//! already carry their input axes and are not re-wrapped.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::densityfunction::caching_density_sampler::CachingDensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;
use crate::net::minecraft::world::level::levelgen::noises;
use crate::net::minecraft::world::level::levelgen::random_state::Shared;
use crate::net::minecraft::world::level::levelgen::synth::blended_noise;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;
use crate::net::minecraft::world::level::levelgen::vertical_anchor__context::Context;

pub struct CompileContextImpl {
    shared: Rc<Shared>,
    compiled: RefCell<HashMap<usize, Rc<dyn DensitySampler>>>,
}

impl CompileContextImpl {
    pub fn new(shared: Rc<Shared>) -> CompileContextImpl {
        CompileContextImpl {
            shared,
            compiled: RefCell::new(HashMap::new()),
        }
    }

    fn new_legacy_instance(&self, seed_offset: i64) -> LegacyRandomSource {
        LegacyRandomSource::new(self.shared.seed + seed_offset)
    }
}

impl CompileContext for CompileContextImpl {
    fn create_noise_sampler(
        &self,
        noise_id: &Identifier,
        parameters: &NormalNoise,
    ) -> Rc<dyn Noise> {
        if *noise_id == noises::temperature_nether() {
            let mut random = self.new_legacy_instance(0);
            Rc::new(parameters.create_for_legacy_nether_biome(&mut random))
        } else if *noise_id == noises::vegetation_nether() {
            let mut random = self.new_legacy_instance(1);
            Rc::new(parameters.create_for_legacy_nether_biome(&mut random))
        } else {
            self.shared.get_or_create_noise(noise_id)
        }
    }

    fn create_random(&self, seed: &Identifier) -> Box<dyn RandomSource> {
        if self.shared.use_legacy_random && *seed == blended_noise::noise_seed() {
            Box::new(self.new_legacy_instance(0))
        } else {
            self.shared.random.from_hash_of_str(&seed.to_string())
        }
    }

    fn create_end_island_random(&self) -> Box<dyn RandomSource> {
        Box::new(LegacyRandomSource::new(self.shared.seed))
    }

    fn vertical_anchors(&self) -> Context {
        self.shared.vertical_anchors
    }

    fn compile(&self, function: &Rc<dyn DensityFunction>) -> Rc<dyn DensitySampler> {
        let key = Rc::as_ptr(function) as *const () as usize;
        if let Some(sampler) = self.compiled.borrow().get(&key) {
            return sampler.clone();
        }
        let sampler = function.compile_sampler(self);
        let axes = function.domain_axes();
        let sampler: Rc<dyn DensitySampler> =
            if axes != 7 && axes != 0 && function.debug_name() != "cache" {
                Rc::new(CachingDensitySampler::with_axes(-1, sampler, axes))
            } else {
                sampler
            };
        self.compiled.borrow_mut().insert(key, sampler.clone());
        sampler
    }
}
