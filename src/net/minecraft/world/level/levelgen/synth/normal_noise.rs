//! Port of `net/minecraft/world/level/levelgen/synth/NormalNoise` —
//! C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30. DIRECT_CODEC/CODEC deferred (the
//! Parameters codec shape is realised in
//! `normal_noise__parameters::Parameters::from_json`).
//!
//! A NormalNoise is a parameter holder: `create(random)` forks two
//! positional factories from the given random and builds a NoiseStack
//! of PerlinNoise layers, first/second per octave seeded by
//! `fromHashOf("octave_<baseOctave+i>")`, second at frequency *
//! INPUT_FACTOR. Octaves with amplitude modifier 0 are skipped
//! entirely (no layer, no seeding).

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::synth::legacy_fbm_initializer;
use crate::net::minecraft::world::level::levelgen::synth::noise_stack::NoiseStack;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise__builder::Builder;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise__normalization::Normalization;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise__octave_info::OctaveInfo;
use crate::net::minecraft::world::level::levelgen::synth::normal_noise__parameters::Parameters;
use crate::net::minecraft::world::level::levelgen::synth::perlin_noise::PerlinNoise;

#[derive(Debug, Clone, PartialEq)]
pub struct NormalNoise {
    pub parameters: Parameters,
    pub octaves: Vec<OctaveInfo>,
    pub normalization_factor: f64,
    range: Interval,
}

impl NormalNoise {
    pub const SAMPLE_COUNT: f64 = 2.0;
    pub const INPUT_FACTOR: f64 = 1.0181268882175227;
    pub const TARGET_DEVIATION: f64 = 0.3333333333333333;
    pub const MAX_OCTAVE_COUNT: i32 = 32;
    pub const MAX_AMPLITUDE: f64 = 1000000.0;
    pub const PERSISTENCE: f64 = 0.5;
    pub const LACUNARITY: f64 = 2.0;

    pub fn new(parameters: Parameters) -> NormalNoise {
        let octaves = NormalNoise::build_octaves(
            parameters.base_octave,
            parameters.base_amplitude,
            parameters.octave_count,
            parameters.normalize != Normalization::Disabled,
            &parameters.amplitude_modifiers,
        );
        let mut target_amplitude: f64 = octaves.iter().map(|o| o.abs_amplitude()).sum();
        let mut normalization_factor =
            NormalNoise::compute_normalization_factor(target_amplitude, &octaves);
        if parameters.normalize == Normalization::Legacy && normalization_factor != 0.0 {
            let parity_normalization_factor = NormalNoise::compute_parity_normalization_factor(
                parameters.base_amplitude,
                parameters.octave_count,
                &parameters.amplitude_modifiers,
            );
            target_amplitude *= parity_normalization_factor / normalization_factor;
            normalization_factor = parity_normalization_factor;
        }
        let range =
            Interval::of_symmetric((target_amplitude * NormalNoise::TARGET_DEVIATION * 6.0) as f32);
        NormalNoise {
            parameters,
            octaves,
            normalization_factor,
            range,
        }
    }

    fn build_octaves(
        base_octave: i32,
        base_amplitude: f64,
        octave_count: i32,
        normalize: bool,
        amplitude_modifiers: &[f64],
    ) -> Vec<OctaveInfo> {
        let mut frequency = 2.0f64.powi(base_octave);
        let mut amplitude = base_amplitude;
        if normalize {
            amplitude *= 0.5f64.powi(-(octave_count - 1)) / (0.5f64.powi(-octave_count) - 1.0);
        }
        let mut octaves = Vec::with_capacity(octave_count.max(0) as usize);
        for i in 0..octave_count {
            let amplitude_modifier = NormalNoise::get_amplitude_modifier(amplitude_modifiers, i);
            if amplitude_modifier != 0.0 {
                let modified_amplitude = amplitude * amplitude_modifier;
                octaves.push(OctaveInfo::new(
                    base_octave + i,
                    frequency,
                    modified_amplitude,
                ));
            }
            frequency *= NormalNoise::LACUNARITY;
            amplitude *= NormalNoise::PERSISTENCE;
        }
        octaves
    }

    fn get_amplitude_modifier(amplitude_modifiers: &[f64], index: i32) -> f64 {
        if amplitude_modifiers.is_empty() {
            1.0
        } else {
            amplitude_modifiers[index as usize]
        }
    }

    fn compute_normalization_factor(target_amplitude: f64, octaves: &[OctaveInfo]) -> f64 {
        let input_deviation = NormalNoise::estimate_deviation(octaves);
        if input_deviation == 0.0 {
            return 0.0;
        }
        let input_sum_deviation = input_deviation * NormalNoise::SAMPLE_COUNT.sqrt();
        let target_deviation = target_amplitude * NormalNoise::TARGET_DEVIATION;
        target_deviation / input_sum_deviation
    }

    fn estimate_deviation(octaves: &[OctaveInfo]) -> f64 {
        let mut variance = 0.0;
        for octave in octaves {
            let layer_deviation = PerlinNoise::STANDARD_DEVIATION * octave.abs_amplitude();
            variance += mth::square_f64(layer_deviation);
        }
        variance.sqrt()
    }

    pub fn builder() -> Builder {
        Builder::new()
    }

    /// `createParity(int firstOctave, DoubleList amplitudes)`
    pub fn create_parity(first_octave: i32, amplitudes: &[f64]) -> NormalNoise {
        if amplitudes.is_empty() {
            panic!("IllegalArgumentException: Need at least 1 amplitude");
        }
        let mut parameters = NormalNoise::builder();
        parameters.set_base_octave(first_octave);
        parameters.set_octave_count(amplitudes.len() as i32);
        let base_amplitude =
            NormalNoise::compute_parity_base_amplitude(parameters.base_octave, amplitudes);
        parameters.set_base_amplitude(base_amplitude);
        for (i, modifier) in amplitudes.iter().enumerate() {
            if *modifier != 1.0 {
                parameters.set_amplitude_modifier(i as i32, *modifier);
            }
        }
        parameters.build()
    }

    fn compute_parity_base_amplitude(base_octave: i32, amplitudes: &[f64]) -> f64 {
        let octaves =
            NormalNoise::build_octaves(base_octave, 1.0, amplitudes.len() as i32, true, amplitudes);
        let target_amplitude: f64 = octaves.iter().map(|o| o.abs_amplitude()).sum();
        let new_normalization_factor =
            NormalNoise::compute_normalization_factor(target_amplitude, &octaves);
        if new_normalization_factor == 0.0 {
            return 1.0;
        }
        let old_normalization_factor = NormalNoise::compute_parity_normalization_factor(
            1.0,
            amplitudes.len() as i32,
            amplitudes,
        );
        old_normalization_factor / new_normalization_factor
    }

    fn compute_parity_normalization_factor(
        base_amplitude: f64,
        octave_count: i32,
        amplitude_modifiers: &[f64],
    ) -> f64 {
        let mut min_octave = i32::MAX;
        let mut max_octave = i32::MIN;
        for i in 0..octave_count {
            let modifier = NormalNoise::get_amplitude_modifier(amplitude_modifiers, i);
            if modifier != 0.0 {
                min_octave = min_octave.min(i);
                max_octave = max_octave.max(i);
            }
        }
        base_amplitude * 0.5 * NormalNoise::TARGET_DEVIATION
            / NormalNoise::parity_expected_deviation(max_octave - min_octave)
    }

    fn parity_expected_deviation(octave_span: i32) -> f64 {
        0.1 * (1.0 + 1.0 / (octave_span + 1) as f64)
    }

    /// `create(RandomSource)` -> the seeded noise instance.
    pub fn create(&self, random: &mut dyn RandomSource) -> NoiseStack {
        let first_random = random.fork_positional();
        let second_random = random.fork_positional();
        let mut stack = NoiseStack::builder();
        for octave in &self.octaves {
            let octave_seed = octave.seed();
            let mut first_source = first_random.from_hash_of_str(&octave_seed);
            let first_noise = PerlinNoise::new(first_source.as_mut());
            let mut second_source = second_random.from_hash_of_str(&octave_seed);
            let second_noise = PerlinNoise::new(second_source.as_mut());
            let value_factor = (self.normalization_factor * octave.amplitude) as f32;
            stack.add(Box::new(first_noise), octave.frequency, value_factor);
            stack.add(
                Box::new(second_noise),
                octave.frequency * NormalNoise::INPUT_FACTOR,
                value_factor,
            );
        }
        stack.build()
    }

    /// Deprecated `createForLegacyNetherBiome(RandomSource)`.
    pub fn create_for_legacy_nether_biome(&self, random: &mut dyn RandomSource) -> NoiseStack {
        let amplitudes: Vec<f64> = if self.parameters.amplitude_modifiers.is_empty() {
            vec![1.0; self.parameters.octave_count as usize]
        } else {
            self.parameters.amplitude_modifiers.clone()
        };
        let first = legacy_fbm_initializer::create_for_legacy_nether_biome(
            random,
            self.parameters.base_octave,
            &amplitudes,
        );
        let second = legacy_fbm_initializer::create_for_legacy_nether_biome(
            random,
            self.parameters.base_octave,
            &amplitudes,
        );
        let value_factor = (self.normalization_factor * self.parameters.base_amplitude) as f32;
        let mut stack = NoiseStack::builder();
        stack.add_stack(first, 1.0, value_factor);
        stack.add_stack(second, NormalNoise::INPUT_FACTOR, value_factor);
        stack.build()
    }

    pub fn range(&self) -> Interval {
        self.range
    }

    pub fn parity_config_string(&self, sb: &mut String, random: &mut dyn RandomSource) {
        sb.push_str("NormalNoise {first: ");
        self.perlin_parity_config_string(sb, random);
        sb.push_str(", second: ");
        self.perlin_parity_config_string(sb, random);
        sb.push('}');
    }

    fn perlin_parity_config_string(&self, sb: &mut String, random: &mut dyn RandomSource) {
        sb.push_str("PerlinNoise{");
        let amplitude_strings: Vec<String> = (0..self.parameters.octave_count)
            .map(|ix| {
                format!(
                    "{:.2}",
                    NormalNoise::get_amplitude_modifier(&self.parameters.amplitude_modifiers, ix)
                )
            })
            .collect();
        sb.push_str(&format!(
            "first octave: {}, amplitudes: [{}], noise levels: [",
            self.parameters.base_octave,
            amplitude_strings.join(", ")
        ));
        let positional = random.fork_positional();
        for i in 0..self.parameters.octave_count {
            sb.push_str(&format!("{i}: "));
            let octave_index = self.parameters.base_octave + i;
            match self
                .octaves
                .iter()
                .find(|info| info.octave_index == octave_index)
            {
                Some(octave) => {
                    let mut source = positional.from_hash_of_str(&octave.seed());
                    PerlinNoise::new(source.as_mut()).parity_config_string(sb);
                }
                None => sb.push_str("null"),
            }
            sb.push_str(", ");
        }
        sb.push_str("]}");
    }
}

impl std::fmt::Display for NormalNoise {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "NormalNoise[parameters={:?}]", self.parameters)
    }
}
