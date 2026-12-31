//! Port of `net/minecraft/world/level/levelgen/Aquifer$Config` —
//! C3a parse, C3b `create`, TESTED_PARTIAL. Decompiled individually
//! + bytecode-checked 2026-12-30. `rewrite` deferred with
//!   DfRewriteRule; the six density functions are parsed exactly.

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::aquifer::Aquifer;
use crate::net::minecraft::world::level::levelgen::aquifer__fluid_picker::FluidPicker;
use crate::net::minecraft::world::level::levelgen::aquifer__noise_based_aquifer::NoiseBasedAquifer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_functions::{
    self, DensityFunctionResolver,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler_set::DensitySamplerSet;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;
use crate::platform::json::Value;

#[derive(Clone)]
pub struct Config {
    pub barrier_noise: Rc<dyn DensityFunction>,
    pub fluid_level_floodedness_noise: Rc<dyn DensityFunction>,
    pub fluid_level_spread_noise: Rc<dyn DensityFunction>,
    pub lava_noise: Rc<dyn DensityFunction>,
    pub exclusion: Rc<dyn DensityFunction>,
    pub surface_level: Rc<dyn DensityFunction>,
}

impl Config {
    pub fn new(
        barrier_noise: Rc<dyn DensityFunction>,
        fluid_level_floodedness_noise: Rc<dyn DensityFunction>,
        fluid_level_spread_noise: Rc<dyn DensityFunction>,
        lava_noise: Rc<dyn DensityFunction>,
        exclusion: Rc<dyn DensityFunction>,
        surface_level: Rc<dyn DensityFunction>,
    ) -> Config {
        Config {
            barrier_noise,
            fluid_level_floodedness_noise,
            fluid_level_spread_noise,
            lava_noise,
            exclusion,
            surface_level,
        }
    }

    /// `create(DensitySamplerSet, PositionalRandomFactory,
    /// DensityVolume, FluidPicker)` -> NoiseBasedAquifer.
    pub fn create(
        &self,
        caching_samplers: &dyn DensitySamplerSet,
        positional_random_factory: Rc<dyn PositionalRandomFactory>,
        volume: &DensityVolume,
        fluid_rule: Rc<dyn FluidPicker>,
    ) -> Box<dyn Aquifer> {
        Box::new(NoiseBasedAquifer::new(
            caching_samplers,
            self,
            positional_random_factory,
            volume,
            fluid_rule,
        ))
    }

    /// CODEC shape: barrier / fluid_level_floodedness /
    /// fluid_level_spread / lava / exclusion / surface_level, each a
    /// density function.
    pub fn from_json(
        value: &Value,
        resolver: &dyn DensityFunctionResolver,
    ) -> Result<Config, String> {
        let field = |name: &str| -> Result<Rc<dyn DensityFunction>, String> {
            let field_value = value
                .get(name)
                .ok_or_else(|| format!("aquifers: missing field '{name}'"))?;
            density_functions::from_json(field_value, resolver)
        };
        Ok(Config::new(
            field("barrier")?,
            field("fluid_level_floodedness")?,
            field("fluid_level_spread")?,
            field("lava")?,
            field("exclusion")?,
            field("surface_level")?,
        ))
    }
}
