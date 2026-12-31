//! Port of
//! `net/minecraft/world/level/levelgen/synth/LegacyFbmInitializer` —
//! C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30. Deprecated; used only by
//! `NormalNoise.createForLegacyNetherBiome`.

use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::synth::noise_stack::NoiseStack;
use crate::net::minecraft::world::level::levelgen::synth::perlin_noise::PerlinNoise;

pub fn create_for_legacy_nether_biome(
    random: &mut dyn RandomSource,
    first_octave: i32,
    amplitudes: &[f64],
) -> NoiseStack {
    let octaves = amplitudes.len() as i32;
    let zero_octave_index = -first_octave;
    let mut noise_levels: Vec<Option<PerlinNoise>> = (0..amplitudes.len()).map(|_| None).collect();
    let zero_octave = PerlinNoise::new(random);
    if zero_octave_index >= 0 && zero_octave_index < octaves {
        let zero_octave_amplitude = amplitudes[zero_octave_index as usize];
        if zero_octave_amplitude != 0.0 {
            noise_levels[zero_octave_index as usize] = Some(zero_octave);
        }
    }
    let mut i = zero_octave_index - 1;
    while i >= 0 {
        if i < octaves {
            let amplitude = amplitudes[i as usize];
            if amplitude != 0.0 {
                noise_levels[i as usize] = Some(PerlinNoise::new(random));
            } else {
                skip_octave(random);
            }
        } else {
            skip_octave(random);
        }
        i -= 1;
    }
    let created = noise_levels.iter().filter(|level| level.is_some()).count();
    let expected = amplitudes.iter().filter(|a| **a != 0.0).count();
    if created != expected {
        panic!(
            "IllegalStateException: Failed to create correct number of \
             noise levels for given non-zero amplitudes"
        );
    }
    if zero_octave_index < octaves - 1 {
        panic!("IllegalArgumentException: Positive octaves are temporarily disabled");
    }
    let mut factor = 2.0f64.powi(-zero_octave_index);
    let mut value_factor = 2.0f64.powi(octaves - 1) / (2.0f64.powi(octaves) - 1.0);
    let mut stack = NoiseStack::builder();
    for (i, noise) in noise_levels.into_iter().enumerate() {
        if let Some(noise) = noise {
            stack.add(
                Box::new(noise),
                factor,
                (value_factor * amplitudes[i]) as f32,
            );
        }
        factor *= 2.0;
        value_factor /= 2.0;
    }
    stack.build()
}

fn skip_octave(random: &mut dyn RandomSource) {
    random.consume_count(262);
}
