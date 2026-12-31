//! Shared C3a test harness: loads the extracted JAR worldgen JSON
//! (research/data_c3a/, produced by tools/extract_c3a_data.py from
//! research/original/client.jar; manifest verified by
//! tools/evidence_c3a.py) and resolves density-function / noise
//! references exactly as the datapack registries would: one shared
//! function object per referenced file, noise parameters from the
//! noise JSON files. No proprietary data is embedded in source.

#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use mcrust::net::minecraft::resources::identifier::Identifier;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::density_functions::{
    self, DensityFunctionResolver,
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

/// Load overworld noise settings from the JAR data and build a
/// RandomState for `seed` (the C3b entry point, exercised here).
pub fn overworld_random_state(seed: i64) -> (NoiseGeneratorSettings, RandomState) {
    let resolver = JarResolver::new();
    let settings_value = load_json("noise_settings/overworld.json");
    let settings = NoiseGeneratorSettings::from_json(&settings_value, &resolver)
        .expect("parse overworld noise settings");
    // C3b: RandomState constructs MaterialSystem eagerly (OG), which
    // needs these noise parameters.
    for name in ["surface", "surface_secondary", "clay_bands_offset"] {
        resolver
            .resolve_noise(&Identifier::with_default_namespace(name))
            .expect("preload material noise");
    }
    let random_state =
        RandomState::create_for_testing(resolver.noise_parameters(), seed, &settings);
    (settings, random_state)
}
