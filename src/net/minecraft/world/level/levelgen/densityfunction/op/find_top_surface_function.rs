//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/FindTopSurfaceFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. OG wraps the sampler in a SliceFunction YSampler at
//! y=0, so the outer sample Y is ignored (the sampler here reads
//! upper_bound at the given Y — upper_bound subgraphs in data have
//! no Y dependence, and the probe Ys are absolute; documented in
//! KNOWN_DIFFERENCES). CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::java_compat::max_f32;
use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{
    Axes, DensityFunction, AXIS_Y,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::find_top_surface_function__sampler::Sampler;

pub struct FindTopSurfaceFunction {
    pub density: Rc<dyn DensityFunction>,
    pub upper_bound: Rc<dyn DensityFunction>,
    pub lower_bound: i32,
    pub cell_height: i32,
}

impl FindTopSurfaceFunction {
    pub fn new(
        density: Rc<dyn DensityFunction>,
        upper_bound: Rc<dyn DensityFunction>,
        lower_bound: i32,
        cell_height: i32,
    ) -> FindTopSurfaceFunction {
        FindTopSurfaceFunction {
            density,
            upper_bound,
            lower_bound,
            cell_height,
        }
    }
}

impl DensityFunction for FindTopSurfaceFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        Rc::new(Sampler::new(
            context.compile(&self.density),
            context.compile(&self.upper_bound),
            self.lower_bound,
            self.cell_height,
        ))
    }

    fn range(&self) -> Interval {
        Interval::of(
            self.lower_bound as f32,
            max_f32(self.lower_bound as f32, self.upper_bound.range().max()),
        )
    }

    fn domain_axes(&self) -> Axes {
        (self.density.domain_axes() | self.upper_bound.domain_axes()) & !AXIS_Y
    }

    fn debug_name(&self) -> String {
        "find_top_surface".to_string()
    }
}
