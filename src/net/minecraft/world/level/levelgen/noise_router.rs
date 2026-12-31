//! Port of `net/minecraft/world/level/levelgen/NoiseRouter` — C3a,
//! TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30. `rewrite` deferred with
//! DfRewriteRule; `createClimateSampler` deferred with Climate.

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_functions::{
    self, DensityFunctionResolver,
};
use crate::platform::json::Value;

#[derive(Clone)]
pub struct NoiseRouter {
    pub temperature: Rc<dyn DensityFunction>,
    pub vegetation: Rc<dyn DensityFunction>,
    pub continents: Rc<dyn DensityFunction>,
    pub erosion: Rc<dyn DensityFunction>,
    pub depth: Rc<dyn DensityFunction>,
    pub ridges: Rc<dyn DensityFunction>,
    pub chunk_surface_level: Rc<dyn DensityFunction>,
    pub final_density: Rc<dyn DensityFunction>,
}

impl NoiseRouter {
    #[allow(clippy::too_many_arguments)] // record components
    pub fn new(
        temperature: Rc<dyn DensityFunction>,
        vegetation: Rc<dyn DensityFunction>,
        continents: Rc<dyn DensityFunction>,
        erosion: Rc<dyn DensityFunction>,
        depth: Rc<dyn DensityFunction>,
        ridges: Rc<dyn DensityFunction>,
        chunk_surface_level: Rc<dyn DensityFunction>,
        final_density: Rc<dyn DensityFunction>,
    ) -> NoiseRouter {
        NoiseRouter {
            temperature,
            vegetation,
            continents,
            erosion,
            depth,
            ridges,
            chunk_surface_level,
            final_density,
        }
    }

    /// CODEC shape: the eight snake_case fields, each a density
    /// function.
    pub fn from_json(
        value: &Value,
        resolver: &dyn DensityFunctionResolver,
    ) -> Result<NoiseRouter, String> {
        let field = |name: &str| -> Result<Rc<dyn DensityFunction>, String> {
            let field_value = value
                .get(name)
                .ok_or_else(|| format!("noise_router: missing field '{name}'"))?;
            density_functions::from_json(field_value, resolver)
        };
        Ok(NoiseRouter::new(
            field("temperature")?,
            field("vegetation")?,
            field("continents")?,
            field("erosion")?,
            field("depth")?,
            field("ridges")?,
            field("chunk_surface_level")?,
            field("final_density")?,
        ))
    }
}
