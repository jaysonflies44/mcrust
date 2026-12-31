//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/ShiftNoiseFunction$ShiftA`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{Axes, DensityFunction};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::noise_function__sampler::Sampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::shift_noise_function;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__const_mul_sampler::ConstMulSampler;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;

pub struct ShiftA {
    pub noise_id: Identifier,
    pub offset_noise: NormalNoise,
}

impl ShiftA {
    pub fn new(noise_id: Identifier, offset_noise: NormalNoise) -> ShiftA {
        ShiftA {
            noise_id,
            offset_noise,
        }
    }
}

impl DensityFunction for ShiftA {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        let noise = context.create_noise_sampler(&self.noise_id, &self.offset_noise);
        Rc::new(ConstMulSampler::new(
            Rc::new(Sampler::new(noise, 0.25, 0.0)),
            4.0,
        ))
    }

    fn range(&self) -> Interval {
        shift_noise_function::range(&self.offset_noise)
    }

    fn domain_axes(&self) -> Axes {
        5
    }

    fn debug_name(&self) -> String {
        "shiftshifta".to_string()
    }
}
