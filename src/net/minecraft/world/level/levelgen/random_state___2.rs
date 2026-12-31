//! Port of `net/minecraft/world/level/levelgen/RandomState$2` (the
//! context-bound DensitySamplerSet) — C3a, TESTED_PARTIAL.
//! Decompiled individually + bytecode-checked 2026-12-30. C3b:
//! owned compiler reference so NoiseChunk/MaterialRuleContext can
//! hold the set (values unchanged).

use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function_compiler::DensityFunctionCompiler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler__bound::Bound;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler_set::DensitySamplerSet;
use crate::net::minecraft::world::level::levelgen::densityfunction::sampler_context::SamplerContext;

#[derive(Clone)]
pub struct SamplerSetImpl {
    compiler: Rc<DensityFunctionCompiler>,
    context: SamplerContext,
}

impl SamplerSetImpl {
    pub fn new(compiler: Rc<DensityFunctionCompiler>, context: SamplerContext) -> SamplerSetImpl {
        SamplerSetImpl { compiler, context }
    }
}

impl DensitySamplerSet for SamplerSetImpl {
    fn get(&self, function: &Rc<dyn DensityFunction>) -> Bound {
        Bound::new(self.compiler.get_sampler(function), self.context)
    }

    fn sample_value(
        &self,
        function: &Rc<dyn DensityFunction>,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> f32 {
        self.compiler
            .get_sampler(function)
            .sample_value(&self.context, block_x, block_y, block_z)
    }
}
