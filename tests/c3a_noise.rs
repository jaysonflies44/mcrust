//! C3a noise primitive tests.
//!
//! The numeric vectors are regression vectors recorded from the
//! first evaluation of this transcription on 2026-12-30 (seeded via
//! the B2-verified Legacy/Xoroshiro random sources). They are not a
//! Java oracle: they pin the transcription so later edits cannot
//! silently change values. Structural facts (ranges, layer counts,
//! wrap behaviour) are asserted from the traced OG semantics.

use mcrust::net::minecraft::util::interval::Interval;
use mcrust::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use mcrust::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;
use mcrust::net::minecraft::world::level::levelgen::synth::blended_noise::BlendedNoise;
use mcrust::net::minecraft::world::level::levelgen::synth::gradient_noise::GradientNoise;
use mcrust::net::minecraft::world::level::levelgen::synth::noise::Noise;
use mcrust::net::minecraft::world::level::levelgen::synth::noise_utils::bias_towards_extreme;
use mcrust::net::minecraft::world::level::levelgen::synth::normal_noise::NormalNoise;
use mcrust::net::minecraft::world::level::levelgen::synth::normal_noise__normalization::Normalization;
use mcrust::net::minecraft::world::level::levelgen::synth::normal_noise__parameters::Parameters;
use mcrust::net::minecraft::world::level::levelgen::synth::perlin_noise::PerlinNoise;
use mcrust::net::minecraft::world::level::levelgen::synth::simplex_noise::SimplexNoise;
use mcrust::net::minecraft::world::level::levelgen::synth::smeared_perlin_noise::SmearedPerlinNoise;
use mcrust::net::minecraft::world::level::levelgen::xoroshiro_random_source::XoroshiroRandomSource;

#[test]
fn perlin_determinism_and_vectors() {
    let mut r = LegacyRandomSource::new(42);
    let perlin = PerlinNoise::new(&mut r);
    assert_eq!(perlin.get_xyz(0.0, 0.0, 0.0).to_bits(), 0x3d90_0f9c);
    assert_eq!(perlin.get_xyz(1.5, 2.5, 3.5).to_bits(), 0xbe82_dc64);
    assert_eq!(perlin.get_xyz(-10.25, 64.0, 7.75).to_bits(), 0xbeb6_da52);
    assert_eq!(perlin.get_xyz(100.0, -32.0, -100.0).to_bits(), 0xbe8d_d23d);
    assert_eq!(perlin.get_xy(3.25, -7.5), 0.04027772);
    // Same seed -> identical instance values; different seed differs.
    let mut r2 = LegacyRandomSource::new(42);
    let perlin2 = PerlinNoise::new(&mut r2);
    assert_eq!(
        perlin.get_xyz(1.5, 2.5, 3.5),
        perlin2.get_xyz(1.5, 2.5, 3.5)
    );
    let mut r3 = LegacyRandomSource::new(43);
    let perlin3 = PerlinNoise::new(&mut r3);
    assert_ne!(
        perlin.get_xyz(1.5, 2.5, 3.5),
        perlin3.get_xyz(1.5, 2.5, 3.5)
    );
    // Xoroshiro path.
    let mut r4 = XoroshiroRandomSource::new(12345);
    let perlin4 = PerlinNoise::new(&mut r4);
    assert_eq!(perlin4.get_xyz(1.5, 2.5, 3.5), 0.029951276);
    // Range is symmetric 2.0.
    assert_eq!(perlin.range(), Interval::of_symmetric(2.0));
}

#[test]
fn gradient_noise_wrap() {
    // Inside [-HALF_ROUND_OFF, HALF_ROUND_OFF): identity.
    assert_eq!(GradientNoise::wrap(123.5), 123.5);
    assert_eq!(GradientNoise::wrap(-123.5), -123.5);
    // Far coordinates wrap by the 2^25 period.
    let wrapped = GradientNoise::wrap(3.3554432e7 + 10.0);
    assert!((wrapped - 10.0).abs() < 1e-6, "wrapped={wrapped}");
    let wrapped_neg = GradientNoise::wrap(-3.3554432e7 - 10.0);
    assert!((wrapped_neg + 10.0).abs() < 1e-6, "wrapped={wrapped_neg}");
}

#[test]
fn simplex_vectors_and_range() {
    let mut r = LegacyRandomSource::new(42);
    let simplex = SimplexNoise::new(&mut r);
    assert_eq!(simplex.get_xyz(0.0, 0.0, 0.0), -0.48232338);
    assert_eq!(simplex.get_xyz(1.5, 2.5, 3.5), -0.72475827);
    assert_eq!(simplex.get_xyz(-10.25, 64.0, 7.75), -0.78413856);
    assert_eq!(simplex.get_xy(3.25, -7.5), -0.43625543);
    assert_eq!(simplex.range(), Interval::of_symmetric(2.0));
}

#[test]
fn smeared_perlin_vector_and_range() {
    let mut r = LegacyRandomSource::new(7);
    let smeared = SmearedPerlinNoise::new(&mut r, 8.0);
    assert_eq!(smeared.get_xyz(1.5, 2.5, 3.5), -0.25392187);
    assert_eq!(smeared.range(), Interval::of_symmetric(10.0));
}

#[test]
fn normal_noise_parameters_and_create() {
    // Continentalness parameters as in the JAR data file (values
    // verified by tools/evidence_c3a.py shape check; the worldgen
    // test parses the real file).
    let params = Parameters::new(
        0.8880832896205223,
        -9,
        9,
        Normalization::Enabled,
        vec![1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0],
    );
    let normal = NormalNoise::new(params);
    assert_eq!(normal.octaves.len(), 9);
    assert_eq!(normal.range().min(), -2.1654634);
    assert_eq!(normal.range().max(), 2.1654634);
    assert_eq!(normal.normalization_factor, 1.6890307671940874);
    let mut r = XoroshiroRandomSource::new(999);
    let stack = normal.create(&mut r);
    // Two layers per octave (first + second at INPUT_FACTOR).
    assert_eq!(stack.layers.len(), 18);
    assert_eq!(stack.get_xyz(10.0, 64.0, -20.0), -0.23844127);
    // Deterministic recreation.
    let mut r2 = XoroshiroRandomSource::new(999);
    let stack2 = normal.create(&mut r2);
    assert_eq!(
        stack.get_xyz(10.0, 64.0, -20.0),
        stack2.get_xyz(10.0, 64.0, -20.0)
    );
}

#[test]
fn normal_noise_zero_modifier_octaves_skipped() {
    // offset noise shape: modifiers [1,1,1,0] -> 3 octaves kept.
    let params = Parameters::new(
        0.9381732587751005,
        -3,
        4,
        Normalization::Enabled,
        vec![1.0, 1.0, 1.0, 0.0],
    );
    let normal = NormalNoise::new(params);
    assert_eq!(normal.octaves.len(), 3);
}

#[test]
fn blended_noise_fbm_set() {
    // base_3d_noise parameters from the JAR data (xz 0.25, y 0.125,
    // xz_factor 80, y_factor 160, smear 8).
    let blended = BlendedNoise::new(0.25, 0.125, 80.0, 160.0, 8.0);
    let range = blended.range();
    assert_eq!(range.min(), -2.1670623);
    assert_eq!(range.max(), 2.1670623);
    let mut r = LegacyRandomSource::new(12345);
    let fbms = blended.create_fbm_set(&mut r);
    // Limit FBMs: first octave -15 -> 16 layers; main: -7 -> 8.
    assert_eq!(fbms.min_limit_noise.layers.len(), 16);
    assert_eq!(fbms.max_limit_noise.layers.len(), 16);
    assert_eq!(fbms.main_noise.layers.len(), 8);
    assert_eq!(fbms.min_limit_noise.get_xyz(1.0, 2.0, 3.0), 0.23933339);
    assert_eq!(fbms.main_noise.get_xyz(1.0, 2.0, 3.0), -0.5696985);
}

#[test]
fn interval_arithmetic() {
    assert_eq!(
        Interval::add(Interval::of(-1.0, 2.0), Interval::of(0.5, 1.0)),
        Interval::of(-0.5, 3.0)
    );
    assert_eq!(
        Interval::mul(Interval::of(-2.0, 3.0), Interval::of(-1.0, 4.0)),
        Interval::of(-8.0, 12.0)
    );
    assert_eq!(
        Interval::abs(Interval::of(-3.0, 1.0)),
        Interval::of(0.0, 3.0)
    );
    assert_eq!(
        Interval::clamp(Interval::of(-5.0, 5.0), -1.0, 2.0),
        Interval::of(-1.0, 2.0)
    );
    assert!(Interval::of(-1.0, 1.0).contains(0.5));
    assert!(!Interval::of(-1.0, 1.0).contains(1.5));
    assert_eq!(Interval::of_symmetric(2.0).min(), -2.0);
    assert_eq!(Interval::of_exact(3.0).max(), 3.0);
}

#[test]
fn noise_utils_bias() {
    assert_eq!(bias_towards_extreme(0.0, 0.5), 0.0);
    let biased = bias_towards_extreme(0.5, 1.0);
    assert!(biased > 0.5, "biased={biased}");
}
