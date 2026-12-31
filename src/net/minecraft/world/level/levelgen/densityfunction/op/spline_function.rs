//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/SplineFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30. CODEC deferred (JSON shape parsed
//! by DensityFunctions::from_json); rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::util::cubic_spline::CubicSpline;
use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{Axes, DensityFunction};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::constant_function__sampler::Sampler as ConstantSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::spline_function__coordinate::Coordinate;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::spline_function__sampler::Sampler;

pub struct SplineFunction {
    pub spline: CubicSpline<Coordinate>,
}

impl SplineFunction {
    pub fn new(spline: CubicSpline<Coordinate>) -> SplineFunction {
        SplineFunction { spline }
    }
}

impl DensityFunction for SplineFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        match &self.spline {
            CubicSpline::Constant(constant) => Rc::new(ConstantSampler::new(constant.value)),
            CubicSpline::Multipoint(multipoint) => Rc::new(Sampler::new(context, multipoint)),
        }
    }

    fn range(&self) -> Interval {
        self.spline.range()
    }

    fn domain_axes(&self) -> Axes {
        let mut axes: Axes = 0;
        self.spline
            .for_each_coordinate(&mut |coordinate: &Coordinate| {
                axes |= coordinate.function.domain_axes();
            });
        axes
    }

    fn debug_name(&self) -> String {
        "spline".to_string()
    }
}
