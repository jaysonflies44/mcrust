//! Port of `net/minecraft/world/level/levelgen/synth/BlendedNoise` —
//! C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30. This is the `old_blended_noise`
//! density node. CODEC ranges: scales/factors [0.001, 1000],
//! smear_scale_multiplier [1, 8] (validated by the JSON loader).
//! rewriteChildren returns self in OG; deferred.

use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{Axes, DensityFunction, ALL_AXES};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::generator::noise_function__sampler::Sampler as NoiseSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__const_add_sampler::ConstAddSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::clamp_function__sampler::Sampler as ClampSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::lerp_function__sampler::Sampler as LerpSampler;
use crate::net::minecraft::world::level::levelgen::synth::blended_noise__fbm_set::FbmSet;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;
use crate::net::minecraft::world::level::levelgen::synth::noise_stack::NoiseStack;
use crate::net::minecraft::world::level::levelgen::synth::smeared_perlin_noise::SmearedPerlinNoise;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlendedNoise {
    pub xz_scale: f64,
    pub y_scale: f64,
    pub xz_factor: f64,
    pub y_factor: f64,
    pub smear_scale_multiplier: f64,
}

pub const BASE_SCALE: f64 = 684.412;
pub const LIMIT_FACTOR: f64 = 0.99998474f32 as f64;
pub const MAIN_FACTOR: f64 = 12.75;
pub const LIMIT_FIRST_OCTAVE: i32 = -15;
pub const MAIN_FIRST_OCTAVE: i32 = -7;

pub fn noise_seed() -> Identifier {
    Identifier::with_default_namespace("terrain")
}

impl BlendedNoise {
    pub fn new(
        xz_scale: f64,
        y_scale: f64,
        xz_factor: f64,
        y_factor: f64,
        smear_scale_multiplier: f64,
    ) -> BlendedNoise {
        BlendedNoise {
            xz_scale,
            y_scale,
            xz_factor,
            y_factor,
            smear_scale_multiplier,
        }
    }

    fn xz_multiplier(&self) -> f64 {
        BASE_SCALE * self.xz_scale
    }

    fn y_multiplier(&self) -> f64 {
        BASE_SCALE * self.y_scale
    }

    pub fn create_fbm_set(&self, random: &mut dyn RandomSource) -> FbmSet {
        let limit_smear_scale_y = self.y_multiplier() * self.smear_scale_multiplier;
        let main_smear_scale_y = limit_smear_scale_y / self.y_factor;
        FbmSet::new(
            BlendedNoise::create_fbm(
                random,
                LIMIT_FIRST_OCTAVE,
                limit_smear_scale_y,
                LIMIT_FACTOR,
            ),
            BlendedNoise::create_fbm(
                random,
                LIMIT_FIRST_OCTAVE,
                limit_smear_scale_y,
                LIMIT_FACTOR,
            ),
            BlendedNoise::create_fbm(random, MAIN_FIRST_OCTAVE, main_smear_scale_y, MAIN_FACTOR),
        )
    }

    pub fn create_fbm(
        random: &mut dyn RandomSource,
        first_octave: i32,
        smear_scale_y: f64,
        mut value_factor: f64,
    ) -> NoiseStack {
        if first_octave > 0 {
            panic!("firstOctave>0");
        }
        let octaves = -first_octave + 1;
        let mut factor = 1.0;
        value_factor /= 2.0f64.powf(octaves as f64) - 1.0;
        let mut stack = NoiseStack::builder();
        for _i in (0..octaves).rev() {
            stack.add(
                Box::new(SmearedPerlinNoise::new(random, smear_scale_y * factor)),
                factor,
                value_factor as f32,
            );
            factor /= 2.0;
            value_factor *= 2.0;
        }
        stack.build()
    }

    fn compute_fbm_range(first_octave: i32, smear_scale_y: f64, mut value_factor: f64) -> Interval {
        let octaves = -first_octave + 1;
        let mut factor = 1.0;
        value_factor /= 2.0f64.powf(octaves as f64) - 1.0;
        let mut range = Interval::of_exact(0.0);
        for _i in (0..octaves).rev() {
            let layer_range = Interval::mul(
                SmearedPerlinNoise::range_for(smear_scale_y * factor),
                Interval::of_exact(value_factor as f32),
            );
            range = Interval::add(range, layer_range);
            factor /= 2.0;
            value_factor *= 2.0;
        }
        range
    }

    pub fn compile_sampler_with_random(
        &self,
        random: &mut dyn RandomSource,
    ) -> Rc<dyn DensitySampler> {
        let fbms = self.create_fbm_set(random);
        let xz_multiplier = self.xz_multiplier();
        let y_multiplier = self.y_multiplier();
        let min_limit_noise: Rc<dyn DensitySampler> = Rc::new(NoiseSampler::new(
            fbms.min_limit_noise.clone() as Rc<dyn Noise>,
            xz_multiplier,
            y_multiplier,
        ));
        let max_limit_noise: Rc<dyn DensitySampler> = Rc::new(NoiseSampler::new(
            fbms.max_limit_noise.clone() as Rc<dyn Noise>,
            xz_multiplier,
            y_multiplier,
        ));
        let main_noise: Rc<dyn DensitySampler> = Rc::new(NoiseSampler::new(
            fbms.main_noise.clone() as Rc<dyn Noise>,
            xz_multiplier / self.xz_factor,
            y_multiplier / self.y_factor,
        ));
        let choice: Rc<dyn DensitySampler> = Rc::new(ClampSampler::new(
            Rc::new(ConstAddSampler::new(main_noise, 0.5)),
            0.0,
            1.0,
        ));
        Rc::new(LerpSampler::new(choice, min_limit_noise, max_limit_noise))
    }
}

impl DensityFunction for BlendedNoise {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        let mut random = context.create_random(&noise_seed());
        self.compile_sampler_with_random(random.as_mut())
    }

    fn range(&self) -> Interval {
        BlendedNoise::compute_fbm_range(
            LIMIT_FIRST_OCTAVE,
            self.y_multiplier() * self.smear_scale_multiplier,
            LIMIT_FACTOR,
        )
    }

    fn domain_axes(&self) -> Axes {
        ALL_AXES
    }

    fn debug_name(&self) -> String {
        "old_blended_noise".to_string()
    }
}
