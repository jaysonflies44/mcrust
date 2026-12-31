//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/DensityFunctionCompiler`
//! — C3a subset, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.
//!
//! Subset: memoised `getSampler` by function identity (OG keys by
//! record equality; identity is the documented adaptation — shared
//! `Rc` subgraphs from the JSON resolver hit the memo, equal-but-
//! distinct subgraphs compile separately with identical values).
//! The optimizer rewrite (`DfRewriteRule` sequence: cache dedup +
//! SLICE_UNIFORM_AXES) and Tracy preprocessing are deferred; cache
//! nodes compile directly to CachingDensitySampler (see
//! CacheFunction docs).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;

pub struct DensityFunctionCompiler {
    context: Rc<dyn CompileContext>,
    samplers: RefCell<HashMap<usize, Rc<dyn DensitySampler>>>,
}

impl DensityFunctionCompiler {
    pub fn new(context: Rc<dyn CompileContext>) -> DensityFunctionCompiler {
        DensityFunctionCompiler {
            context,
            samplers: RefCell::new(HashMap::new()),
        }
    }

    pub fn get_sampler(&self, function: &Rc<dyn DensityFunction>) -> Rc<dyn DensitySampler> {
        let key = Rc::as_ptr(function) as *const () as usize;
        if let Some(sampler) = self.samplers.borrow().get(&key) {
            return sampler.clone();
        }
        let sampler = function.compile_sampler(self.context.as_ref());
        self.samplers.borrow_mut().insert(key, sampler.clone());
        sampler
    }

    pub fn context(&self) -> &Rc<dyn CompileContext> {
        &self.context
    }
}
