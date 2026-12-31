//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/CacheFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.
//!
//! OG `compileSampler` throws "Cannot compile cache before it has
//! been deduplicated": DensityFunctionCompiler's rewrite assigns
//! each distinct cache input a cache id and wraps it in a
//! CachingDensitySampler. This port compiles a cache node directly
//! to a CachingDensitySampler with its own cell (value identity,
//! same single-entry point-cache behaviour; documented deviation in
//! KNOWN_DIFFERENCES). CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::caching_density_sampler::CachingDensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{
    Axes, DensityFunction,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;

pub struct CacheFunction {
    pub input: Rc<dyn DensityFunction>,
}

impl CacheFunction {
    pub fn new(input: Rc<dyn DensityFunction>) -> CacheFunction {
        CacheFunction { input }
    }
}

impl DensityFunction for CacheFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        Rc::new(CachingDensitySampler::with_axes(
            -1,
            context.compile(&self.input),
            self.input.domain_axes(),
        ))
    }

    fn range(&self) -> Interval {
        self.input.range()
    }

    fn domain_axes(&self) -> Axes {
        self.input.domain_axes()
    }

    fn debug_name(&self) -> String {
        "cache".to_string()
    }
}
