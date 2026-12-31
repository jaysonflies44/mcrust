//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/NoiseFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30.
//!
//! Adaptation: `Holder<NormalNoise>` is realised as the noise
//! identifier + its `NormalNoise` parameters (no Holder registry
//! yet); compile asks the context for the noise instance by id,
//! exactly where OG asks for the holder. Shift defaults are
//! `DensityFunctions.zero()`; the zero checks compare constant value
//! (OG: record equality with zero()). CODEC / rewriteChildren
//! deferred.

use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{Axes, DensityFunction, ALL_AXES};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::noise_function__sampler::Sampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::noise_function__shifted_xyz_sampler::ShiftedXyzSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::noise_function__shifted_xz_sampler::ShiftedXzSampler;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;

pub struct NoiseFunction {
    pub noise_id: Identifier,
    pub noise_parameters: NormalNoise,
    pub xz_scale: f64,
    pub y_scale: f64,
    pub shift_x: Rc<dyn DensityFunction>,
    pub shift_y: Rc<dyn DensityFunction>,
    pub shift_z: Rc<dyn DensityFunction>,
}

impl NoiseFunction {
    pub fn new(
        noise_id: Identifier,
        noise_parameters: NormalNoise,
        xz_scale: f64,
        y_scale: f64,
        shift_x: Rc<dyn DensityFunction>,
        shift_y: Rc<dyn DensityFunction>,
        shift_z: Rc<dyn DensityFunction>,
    ) -> NoiseFunction {
        NoiseFunction {
            noise_id,
            noise_parameters,
            xz_scale,
            y_scale,
            shift_x,
            shift_y,
            shift_z,
        }
    }

    fn is_zero(function: &Rc<dyn DensityFunction>) -> bool {
        function.as_constant() == Some(0.0)
    }
}

impl DensityFunction for NoiseFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        let noise = context.create_noise_sampler(&self.noise_id, &self.noise_parameters);
        if NoiseFunction::is_zero(&self.shift_x)
            && NoiseFunction::is_zero(&self.shift_y)
            && NoiseFunction::is_zero(&self.shift_z)
        {
            return Rc::new(Sampler::new(noise, self.xz_scale, self.y_scale));
        }
        let shift_x = context.compile(&self.shift_x);
        let shift_z = context.compile(&self.shift_z);
        if NoiseFunction::is_zero(&self.shift_y) {
            Rc::new(ShiftedXzSampler::new(
                shift_x,
                shift_z,
                noise,
                self.xz_scale,
                self.y_scale,
            ))
        } else {
            Rc::new(ShiftedXyzSampler::new(
                shift_x,
                context.compile(&self.shift_y),
                shift_z,
                noise,
                self.xz_scale,
                self.y_scale,
            ))
        }
    }

    fn range(&self) -> Interval {
        self.noise_parameters.range()
    }

    fn domain_axes(&self) -> Axes {
        let mut axes = ALL_AXES;
        if self.y_scale == 0.0 {
            axes &= -3;
        }
        if self.xz_scale == 0.0 {
            axes &= -6;
        }
        axes | self.shift_x.domain_axes() | self.shift_y.domain_axes() | self.shift_z.domain_axes()
    }

    fn debug_name(&self) -> String {
        format!("noise({})", self.noise_id)
    }
}
