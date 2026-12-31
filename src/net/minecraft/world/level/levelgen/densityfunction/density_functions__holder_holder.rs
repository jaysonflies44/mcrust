//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/DensityFunctions$HolderHolder`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.
//!
//! Adaptation: `Holder<DensityFunction>` is realised as the registry
//! identifier + the resolved function. Range/domainAxes memoisation
//! is value-identical without the cache cells. codec() throws in OG
//! and is deferred; rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{Axes, DensityFunction};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;

pub struct HolderHolder {
    pub id: Identifier,
    pub function: Rc<dyn DensityFunction>,
}

impl HolderHolder {
    pub fn new(id: Identifier, function: Rc<dyn DensityFunction>) -> HolderHolder {
        HolderHolder { id, function }
    }
}

impl DensityFunction for HolderHolder {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        context.compile(&self.function)
    }

    fn range(&self) -> Interval {
        self.function.range()
    }

    fn domain_axes(&self) -> Axes {
        self.function.domain_axes()
    }

    fn debug_name(&self) -> String {
        self.id.to_string()
    }

    fn as_constant(&self) -> Option<f32> {
        self.function.as_constant()
    }
}
