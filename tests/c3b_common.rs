//! Shared C3b test harness: JAR worldgen JSON (research/data_c3a/,
//! tools/extract_c3a_data.py) resolved as the datapack registries
//! would — one shared object per referenced density function /
//! material rule / material condition, all noise parameters
//! preloaded. G8: real biome source, carvers and features.

#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::resources::identifier::Identifier;
use mcrust::net::minecraft::world::level::chunk::level_chunk::LevelChunk;
use mcrust::net::minecraft::world::level::chunk::paletted_container_factory::PalettedContainerFactory;
use mcrust::net::minecraft::world::level::chunk_pos::ChunkPos;
use mcrust::net::minecraft::world::level::level_height_accessor::LevelHeightAccessorImpl;
use mcrust::net::minecraft::world::level::levelgen::chunk_terrain_builder::FillReport;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::density_functions::{
    self, DensityFunctionResolver,
};
use mcrust::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;
use mcrust::net::minecraft::world::level::levelgen::material::material_rules::{
    self, MaterialResolver,
};
use mcrust::net::minecraft::world::level::levelgen::material::rule::material_rule::MaterialRule;
use mcrust::net::minecraft::world::level::levelgen::noise_based_chunk_generator::{
    GenerationReport, NoiseBasedChunkGenerator, WorldgenData,
};
use mcrust::net::minecraft::world::level::levelgen::noise_generator_settings::NoiseGeneratorSettings;
use mcrust::net::minecraft::world::level::levelgen::random_state::RandomState;
use mcrust::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;
use mcrust::net::minecraft::world::level::levelgen::synth::normal_noise__parameters::Parameters;
use mcrust::platform::json::{self, Value};

pub fn data_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("research/data_c3a/data/minecraft/worldgen")
        .join(relative)
}

pub fn load_json(relative: &str) -> Value {
    let path = data_path(relative);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "missing {} ({e}); run python3 tools/extract_c3a_data.py",
            path.display()
        )
    });
    json::parse(&text).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()))
}

pub struct JarResolver {
    functions: RefCell<HashMap<Identifier, Rc<dyn DensityFunction>>>,
    noises: RefCell<HashMap<Identifier, NormalNoise>>,
    rules: RefCell<HashMap<Identifier, Rc<dyn MaterialRule>>>,
    conditions: RefCell<HashMap<Identifier, Rc<dyn MaterialCondition>>>,
}

impl Default for JarResolver {
    fn default() -> JarResolver {
        JarResolver::new()
    }
}

impl JarResolver {
    pub fn new() -> JarResolver {
        JarResolver {
            functions: RefCell::new(HashMap::new()),
            noises: RefCell::new(HashMap::new()),
            rules: RefCell::new(HashMap::new()),
            conditions: RefCell::new(HashMap::new()),
        }
    }

    pub fn preload_all_noises(&self) {
        let dir = data_path("noise");
        for entry in fs::read_dir(&dir).expect("noise data dir") {
            let path = entry.expect("noise entry").path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            let name = path
                .file_stem()
                .expect("noise file stem")
                .to_string_lossy()
                .to_string();
            self.resolve_noise(&Identifier::with_default_namespace(&name))
                .expect("preload noise");
        }
    }

    pub fn noise_parameters(&self) -> HashMap<Identifier, NormalNoise> {
        self.noises.borrow().clone()
    }
}

impl DensityFunctionResolver for JarResolver {
    fn resolve_function(&self, id: &Identifier) -> Result<Rc<dyn DensityFunction>, String> {
        if let Some(function) = self.functions.borrow().get(id) {
            return Ok(function.clone());
        }
        let value = load_json(&format!("density_function/{}.json", id.get_path()));
        let function = density_functions::from_json(&value, self)?;
        self.functions
            .borrow_mut()
            .insert(id.clone(), function.clone());
        Ok(function)
    }

    fn resolve_noise(&self, id: &Identifier) -> Result<NormalNoise, String> {
        if let Some(noise) = self.noises.borrow().get(id) {
            return Ok(noise.clone());
        }
        let value = load_json(&format!("noise/{}.json", id.get_path()));
        let noise = NormalNoise::new(Parameters::from_json(&value)?);
        self.noises.borrow_mut().insert(id.clone(), noise.clone());
        Ok(noise)
    }
}

impl MaterialResolver for JarResolver {
    fn resolve_rule(&self, id: &Identifier) -> Result<Rc<dyn MaterialRule>, String> {
        if let Some(rule) = self.rules.borrow().get(id) {
            return Ok(rule.clone());
        }
        let value = load_json(&format!("material_rule/{}.json", id.get_path()));
        let rule = material_rules::rule_from_json(&value, self)?;
        self.rules.borrow_mut().insert(id.clone(), rule.clone());
        Ok(rule)
    }

    fn resolve_condition(&self, id: &Identifier) -> Result<Rc<dyn MaterialCondition>, String> {
        if let Some(condition) = self.conditions.borrow().get(id) {
            return Ok(condition.clone());
        }
        let value = load_json(&format!("material_condition/{}.json", id.get_path()));
        let condition = material_rules::condition_from_json(&value, self)?;
        self.conditions
            .borrow_mut()
            .insert(id.clone(), condition.clone());
        Ok(condition)
    }
}

pub struct World {
    pub resolver: JarResolver,
    pub settings: NoiseGeneratorSettings,
    pub random_state: RandomState,
    pub generator: NoiseBasedChunkGenerator,
    pub registries: Rc<BuiltInRegistries>,
    pub factory: PalettedContainerFactory,
}

pub fn overworld(seed: i64) -> World {
    let resolver = JarResolver::new();
    resolver.preload_all_noises();
    let settings_value = load_json("noise_settings/overworld.json");
    let settings = NoiseGeneratorSettings::from_json(&settings_value, &resolver)
        .expect("parse overworld noise settings");
    let material_rule = resolver
        .resolve_rule(&settings.material_rule)
        .expect("resolve material rule");
    let random_state =
        RandomState::create_for_testing(resolver.noise_parameters(), seed, &settings);
    let data_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("research/data_c3a");
    let worldgen_data = WorldgenData::load(&data_root).expect("load worldgen data");
    let generator = NoiseBasedChunkGenerator::new(settings.clone(), material_rule, worldgen_data)
        .expect("generator");
    let registries = Rc::new(BuiltInRegistries::bootstrap());
    let factory = PalettedContainerFactory::create(&registries, 68, 1);
    World {
        resolver,
        settings,
        random_state,
        generator,
        registries,
        factory,
    }
}

impl World {
    pub fn height_accessor(&self) -> LevelHeightAccessorImpl {
        LevelHeightAccessorImpl::create(
            self.settings.noise_settings.min_y,
            self.settings.noise_settings.height,
        )
    }

    pub fn generate(&self, chunk_pos: ChunkPos) -> (LevelChunk, FillReport) {
        let (chunk, report) = self.generate_full(chunk_pos);
        (chunk, report.fill)
    }

    pub fn generate_full(&self, chunk_pos: ChunkPos) -> (LevelChunk, GenerationReport) {
        let mut chunk = LevelChunk::new(chunk_pos, self.height_accessor(), &self.factory);
        let report = self.generator.generate_chunk(
            &mut chunk,
            &self.random_state,
            self.registries.clone(),
            &self.factory,
        );
        (chunk, report)
    }

    pub fn resolve_function(&self, id: &Identifier) -> Rc<dyn DensityFunction> {
        self.resolver
            .resolve_function(id)
            .expect("resolve density function")
    }
}

/// Deterministic FNV-1a hash over placed block state ids in
/// x/z/y order (test reproducibility only, not an OG format).
pub fn chunk_hash(chunk: &LevelChunk, registries: &BuiltInRegistries) -> u64 {
    let pos = chunk.get_pos();
    let mut hash: u64 = 0xcbf29ce484222325;
    for x in 0..16 {
        for z in 0..16 {
            for y in -64..320 {
                let state = chunk.get_block_state_xyz(
                    pos.get_min_block_x() + x,
                    y,
                    pos.get_min_block_z() + z,
                );
                let _ = registries;
                let id = state.get_block_id() as u64;
                hash ^= id.wrapping_add(0x9e3779b97f4a7c15);
                hash = hash.wrapping_mul(0x100000001b3);
            }
        }
    }
    hash
}
