//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/upscale/UpscaleFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30. CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{Axes, DensityFunction};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::polymorphic_upscaler::PolymorphicUpscaler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__axis::Axis;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__mode::Mode;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__nearest_neighbor_sampler::NearestNeighborSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__sampler::Sampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler__parameters::Parameters;

pub struct UpscaleFunction {
    pub input: Rc<dyn DensityFunction>,
    pub x: Axis,
    pub y: Axis,
    pub z: Axis,
}

impl UpscaleFunction {
    pub fn new(input: Rc<dyn DensityFunction>, x: Axis, y: Axis, z: Axis) -> UpscaleFunction {
        UpscaleFunction { input, x, y, z }
    }
}

impl DensityFunction for UpscaleFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        let input = context.compile(&self.input);
        if self.x.mode == Mode::NearestNeighbor
            && self.y.mode == Mode::NearestNeighbor
            && self.z.mode == Mode::NearestNeighbor
        {
            return Rc::new(NearestNeighborSampler::new(
                input,
                self.x.cell_size,
                self.y.cell_size,
                self.z.cell_size,
            ));
        }
        let value_upscaler = PolymorphicUpscaler::new(Parameters::new(
            self.x.mode,
            self.y.mode,
            self.z.mode,
            self.x.cell_size,
            self.y.cell_size,
            self.z.cell_size,
        ));
        Rc::new(Sampler::new(input, value_upscaler, self.x, self.y, self.z))
    }

    fn range(&self) -> Interval {
        let range = self.input.range();
        let range = self.z.modify_range(range);
        let range = self.x.modify_range(range);
        self.y.modify_range(range)
    }

    fn domain_axes(&self) -> Axes {
        self.input.domain_axes()
    }

    fn debug_name(&self) -> String {
        "upscale".to_string()
    }
}
