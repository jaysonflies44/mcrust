//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/generator/ShiftNoiseFunction$ShiftB`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{Axes, DensityFunction};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::shift_noise_function;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::shift_noise_function__shift_b___1::ShiftBSampler;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;

pub struct ShiftB {
    pub noise_id: Identifier,
    pub offset_noise: NormalNoise,
}

impl ShiftB {
    pub fn new(noise_id: Identifier, offset_noise: NormalNoise) -> ShiftB {
        ShiftB {
            noise_id,
            offset_noise,
        }
    }
}

impl DensityFunction for ShiftB {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        let noise = context.create_noise_sampler(&self.noise_id, &self.offset_noise);
        Rc::new(ShiftBSampler::new(noise))
    }

    fn range(&self) -> Interval {
        shift_noise_function::range(&self.offset_noise)
    }

    fn domain_axes(&self) -> Axes {
        5
    }

    fn debug_name(&self) -> String {
        "shift_b".to_string()
    }
}
