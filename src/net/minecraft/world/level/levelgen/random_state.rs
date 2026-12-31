//! Port of `net/minecraft/world/level/levelgen/RandomState` — C3a
//! subset, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.
//!
//! Construction (exact): algorithm = legacy if useLegacyRandom else
//! xoroshiro; root positional factory =
//! `algorithm.newInstance(seed).forkPositional()`. Noise instances
//! are created lazily by identifier, each seeded solely by
//! `root.fromHashOf("minecraft:<noise>")` (Noises.instantiate), so
//! instantiation order cannot affect values. Positional randoms are
//! `root.fromHashOf(name).forkPositional()`, lazily cached.
//!
//! C3b: MaterialSystem constructed eagerly as OG
//! (`new MaterialSystem(this, seaLevel, router.chunkSurfaceLevel(),
//! this.random)`); the caller must supply surface /
//! surface_secondary / clay_bands_offset noise parameters.
//! Deferred: density buffer pools, createForGenerator (ChunkGenerator),
//! createClimateSampler (Climate). `HolderGetter<NormalNoise>` is
//! realised as the parameter map supplied by the caller (JAR data in
//! tests); `getOrCreateNoise` takes the noise identifier (see
//! Noises adaptation).
//!
//! Ownership adaptation: shared state lives in `Rc<Shared>` so the
//! compile context (RandomState$1) and sampler set (RandomState$2)
//! can reference it without cycles through RandomState itself.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function_compiler::DensityFunctionCompiler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;
use crate::net::minecraft::world::level::levelgen::material::material_system::MaterialSystem;
use crate::net::minecraft::world::level::levelgen::noise_generator_settings::NoiseGeneratorSettings;
use crate::net::minecraft::world::level::levelgen::noise_router::NoiseRouter;
use crate::net::minecraft::world::level::levelgen::noises;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;
use crate::net::minecraft::world::level::levelgen::random_state___1::CompileContextImpl;
use crate::net::minecraft::world::level::levelgen::random_state___2::SamplerSetImpl;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;
use crate::net::minecraft::world::level::levelgen::vertical_anchor__context::Context;
use crate::net::minecraft::world::level::levelgen::worldgen_random__algorithm::Algorithm;

pub struct Shared {
    pub seed: i64,
    pub use_legacy_random: bool,
    pub random: Rc<dyn PositionalRandomFactory>,
    pub noises: HashMap<Identifier, NormalNoise>,
    pub vertical_anchors: Context,
    pub noise_instances: RefCell<HashMap<Identifier, Rc<dyn Noise>>>,
    pub positional_randoms: RefCell<HashMap<Identifier, Rc<dyn PositionalRandomFactory>>>,
}

impl Shared {
    pub fn get_or_create_noise(&self, noise: &Identifier) -> Rc<dyn Noise> {
        if let Some(instance) = self.noise_instances.borrow().get(noise) {
            return instance.clone();
        }
        let instance = noises::instantiate(&self.noises, self.random.as_ref(), noise);
        self.noise_instances
            .borrow_mut()
            .insert(noise.clone(), instance.clone());
        instance
    }

    pub fn get_or_create_random_factory(
        &self,
        name: &Identifier,
    ) -> Rc<dyn PositionalRandomFactory> {
        if let Some(factory) = self.positional_randoms.borrow().get(name) {
            return factory.clone();
        }
        let mut random = self.random.from_hash_of_str(&name.to_string());
        let factory: Rc<dyn PositionalRandomFactory> = Rc::from(random.fork_positional());
        self.positional_randoms
            .borrow_mut()
            .insert(name.clone(), factory.clone());
        factory
    }
}

pub struct RandomState {
    shared: Rc<Shared>,
    router: NoiseRouter,
    density_function_compiler: Rc<DensityFunctionCompiler>,
    material_system: Rc<MaterialSystem>,
}

impl RandomState {
    pub fn new(
        noises: HashMap<Identifier, NormalNoise>,
        seed: i64,
        use_legacy_random: bool,
        router: NoiseRouter,
        vertical_anchors: Context,
    ) -> RandomState {
        let random_algorithm = if use_legacy_random {
            Algorithm::Legacy
        } else {
            Algorithm::Xoroshiro
        };
        let mut root_random = random_algorithm.new_instance(seed);
        let shared = Rc::new(Shared {
            seed,
            use_legacy_random,
            random: Rc::from(root_random.fork_positional()),
            noises,
            vertical_anchors,
            noise_instances: RefCell::new(HashMap::new()),
            positional_randoms: RefCell::new(HashMap::new()),
        });
        let compile_context = Rc::new(CompileContextImpl::new(shared.clone()));
        // OG: new MaterialSystem(this, verticalAnchors.seaLevel(),
        // router.chunkSurfaceLevel(), this.random) — noiseRandom is
        // the root positional factory itself.
        let material_system = Rc::new(MaterialSystem::new(
            shared.clone(),
            vertical_anchors.sea_level,
            router.chunk_surface_level.clone(),
            shared.random.clone(),
        ));
        RandomState {
            shared,
            router,
            density_function_compiler: Rc::new(DensityFunctionCompiler::new(compile_context)),
            material_system,
        }
    }

    /// `createForTesting(noises, seed, generatorSettings)`.
    pub fn create_for_testing(
        noises: HashMap<Identifier, NormalNoise>,
        seed: i64,
        generator_settings: &NoiseGeneratorSettings,
    ) -> RandomState {
        let noise_settings = generator_settings.noise_settings;
        let vertical_anchors = Context::new(
            noise_settings.min_y,
            noise_settings.height,
            generator_settings.sea_level,
        );
        RandomState::new(
            noises,
            seed,
            generator_settings.use_legacy_random_source,
            generator_settings.noise_router.clone(),
            vertical_anchors,
        )
    }

    pub fn samplers_with_context(&self, context: SamplerContext) -> SamplerSetImpl {
        SamplerSetImpl::new(self.density_function_compiler.clone(), context)
    }

    pub fn material_system(&self) -> &Rc<MaterialSystem> {
        &self.material_system
    }

    /// Root positional random factory (OG RandomState.random).
    pub fn positional_random(&self) -> Rc<dyn PositionalRandomFactory> {
        self.shared.random.clone()
    }

    pub fn get_or_create_noise(&self, noise: &Identifier) -> Rc<dyn Noise> {
        self.shared.get_or_create_noise(noise)
    }

    pub fn get_or_create_random_factory(
        &self,
        name: &Identifier,
    ) -> Rc<dyn PositionalRandomFactory> {
        self.shared.get_or_create_random_factory(name)
    }

    pub fn get_sampler(&self, function: &Rc<dyn DensityFunction>) -> Rc<dyn DensitySampler> {
        self.density_function_compiler.get_sampler(function)
    }

    pub fn sample_block_value_uncached(
        &self,
        function: &Rc<dyn DensityFunction>,
        x: i32,
        y: i32,
        z: i32,
    ) -> f32 {
        self.get_sampler(function)
            .sample_value(&SamplerContext::EMPTY_UNCACHED, x, y, z)
    }

    pub fn seed(&self) -> i64 {
        self.shared.seed
    }

    pub fn vertical_anchors(&self) -> Context {
        self.shared.vertical_anchors
    }

    pub fn router(&self) -> &NoiseRouter {
        &self.router
    }

    pub fn shared(&self) -> &Rc<Shared> {
        &self.shared
    }
}
