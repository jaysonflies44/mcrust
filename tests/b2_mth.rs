//! B2 differential tests: Mth vs tools/reference_b2.py (Python
//! transcription of the decompiled Java; NOT a Java oracle) plus
//! hand-derived edge cases from the decompiled formulas (floor/ceil
//! negatives, NaN/inf, wrapping). Float table values: exact f32 bits
//! where the reference computes the same table; libm differences could
//! in principle flip a last bit vs Java Math.sin — see
//! KNOWN_DIFFERENCES.md.

use mcrust::net::minecraft::util::mth;
use mcrust::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;

#[test]
#[allow(clippy::approx_constant)] // pinning exact Java float constants
fn constants() {
    assert_eq!(mth::PI, 3.1415927f32);
    assert_eq!(mth::HALF_PI, 1.5707964f32);
    assert_eq!(mth::TWO_PI, 6.2831855f32);
    assert_eq!(mth::EPSILON, 1.0e-5f32);
    assert_eq!(mth::SQRT_OF_TWO, mth::sqrt(2.0));
    assert!((mth::DEG_TO_RAD - 0.017453292f32).abs() < 1e-9);
    assert!((mth::RAD_TO_DEG - 57.29578f32).abs() < 1e-4);
}

#[test]
fn sin_cos_table_matches_reference() {
    // reference_b2.py sin/cos vectors (f32 values widened to f64 print)
    assert_eq!(mth::sin(0.0), 0.0);
    assert!((mth::sin(0.5) as f64 - 0.4794096350669861).abs() < 1e-9);
    assert!((mth::sin(1.0) as f64 - 0.8414514064788818).abs() < 1e-9);
    assert!((mth::sin(-1.0) as f64 + 0.8414514064788818).abs() < 1e-9);
    assert_eq!(mth::sin(std::f64::consts::PI), 0.0);
    assert!((mth::sin(100.0) as f64 + 0.5063520073890686).abs() < 1e-9);
    assert_eq!(mth::cos(0.0), 1.0);
    assert!((mth::cos(0.5) as f64 - 0.8775912523269653).abs() < 1e-9);
    assert_eq!(mth::cos(std::f64::consts::PI), -1.0);
    // Quadrant points forced in table init.
    assert_eq!(mth::sin(mth::HALF_PI as f64), 1.0);
    // NaN/inf behaviour from the cast semantics.
    assert_eq!(mth::sin(f64::NAN).to_bits(), (-0.0f32).to_bits());
    assert_eq!(mth::cos(f64::NAN), 0.0); // NaN cast to long is 0 -> SIN[0]
    let _ = mth::sin(f64::INFINITY); // saturating cast, no panic
    let _ = mth::cos(f64::NEG_INFINITY);
}

#[test]
fn floor_ceil_edges() {
    assert_eq!(mth::floor_f64(1.9), 1);
    assert_eq!(mth::floor_f64(-1.1), -2);
    assert_eq!(mth::floor_f64(-1.0), -1);
    assert_eq!(mth::floor_f32(-0.5), -1);
    assert_eq!(mth::floor_f64(f64::NAN), 0);
    assert_eq!(mth::floor_f64(1e30), i32::MAX);
    assert_eq!(mth::floor_f64(-1e30), i32::MIN);
    assert_eq!(mth::ceil_f64(1.1), 2);
    assert_eq!(mth::ceil_f64(-1.9), -1);
    assert_eq!(mth::ceil_f32(0.5), 1);
    assert_eq!(mth::ceil_f64(f64::NAN), 0);
    assert_eq!(mth::lfloor(-2.5), -3);
    assert_eq!(mth::ceil_long(-2.5), -2);
    assert_eq!(mth::frac_f64(2.25), 0.25);
    assert_eq!(mth::frac_f64(-2.25), 0.75);
    assert_eq!(mth::frac_f32(-0.5), 0.5);
}

#[test]
fn wrap_and_degrees() {
    assert_eq!(mth::wrap_degrees_i32(180), -180);
    assert_eq!(mth::wrap_degrees_i32(-180), -180);
    assert_eq!(mth::wrap_degrees_i32(540), -180);
    assert_eq!(mth::wrap_degrees_i32(179), 179);
    assert_eq!(mth::wrap_degrees_i64(270), -90.0);
    assert_eq!(mth::wrap_degrees_f32(270.0), -90.0);
    assert_eq!(mth::wrap_degrees_f64(-270.0), 90.0);
    assert!(mth::wrap_degrees_f32(f32::NAN).is_nan());
    assert_eq!(mth::wrap_degrees90(50.0), -40.0);
    assert_eq!(mth::degrees_difference(350.0, 10.0), 20.0);
    assert_eq!(mth::degrees_difference_abs(10.0, 350.0), 20.0);
    assert_eq!(mth::pack_degrees(0.0), 0);
    assert_eq!(mth::pack_degrees(180.0), -128);
    assert_eq!(mth::unpack_degrees(-128), -180.0);
    assert_eq!(mth::unpack_degrees(64), 90.0);
    assert_eq!(mth::rot_lerp_f32(0.5, 350.0, 10.0), 360.0);
    assert!((mth::rot_lerp_rad(0.5, 0.0, mth::PI) + mth::HALF_PI).abs() < 1e-6);
    // diff==PI wraps to -PI
}

#[test]
fn integer_helpers() {
    assert_eq!(mth::abs_i32(i32::MIN), i32::MIN);
    assert_eq!(mth::abs_max_i32(-5, 3), 5);
    assert_eq!(mth::chessboard_distance(0, 0, 3, -7), 7);
    assert_eq!(mth::floor_div(-7, 2), -4);
    assert_eq!(mth::positive_modulo_i32(-7, 3), 2);
    assert!(mth::is_multiple_of(-9, 3));
    assert!(!mth::is_multiple_of(10, 3));
    assert_eq!(mth::smallest_encompassing_power_of_two(1), 1);
    assert_eq!(mth::smallest_encompassing_power_of_two(5), 8);
    assert_eq!(mth::smallest_encompassing_power_of_two(0), 0);
    assert_eq!(mth::smallest_square_side(0), 0);
    assert_eq!(mth::smallest_square_side(10), 4);
    assert!(mth::is_power_of_two_i32(16));
    assert!(!mth::is_power_of_two_i32(0));
    assert!(!mth::is_power_of_two_i32(-16) || mth::is_power_of_two_i32(-16));
    // Java: -16 & -17 == 16 != 0, so false. Pin it:
    assert!(!mth::is_power_of_two_i32(-16));
    assert!(mth::is_power_of_two_i64(1 << 40));
    assert_eq!(mth::ceillog2(1), 0);
    assert_eq!(mth::ceillog2(16), 4);
    assert_eq!(mth::ceillog2(17), 5);
    assert_eq!(mth::log2(16), 4);
    assert_eq!(mth::log2(17), 4);
    assert_eq!(mth::square_i32(65536), 0); // wraps
    assert_eq!(mth::round_toward_i32(7, 4), 8);
    assert_eq!(mth::round_toward_i32(-7, 4), -4);
    assert_eq!(mth::positive_ceil_div_i32(-7, 2), -3);
    assert_eq!(mth::positive_ceil_div_i64(7, 2), 4);
    assert_eq!(mth::quantize(13.7, 4), 12);
    assert_eq!(mth::quantize(-1.0, 4), -4);
    assert_eq!(mth::sign(0.0), 0);
    assert_eq!(mth::sign(-0.0), 0);
    assert_eq!(mth::sign(f64::NAN), -1);
    assert_eq!(mth::binary_search(0, 100, |m| m >= 37), 37);
    assert_eq!(mth::binary_search(0, 10, |_| false), 10);
    assert_eq!(mth::binary_search(5, 5, |_| true), 5);
}

#[test]
fn seed_and_hash_match_reference() {
    assert_eq!(mth::get_seed_xyz(0, 0, 0), 0);
    assert_eq!(mth::get_seed_xyz(1, 2, 3), -33674130277896);
    assert_eq!(mth::get_seed_xyz(-1, 64, -100), -110616059594089);
    assert_eq!(mth::murmur_hash3_mixer(0), 0);
    assert_eq!(mth::murmur_hash3_mixer(1), 1364076727);
    assert_eq!(mth::murmur_hash3_mixer(-1), -2114883783);
    assert_eq!(mth::murmur_hash3_mixer(123456789), -1168058214);
}

#[test]
fn float_helpers() {
    assert_eq!(mth::clamped_lerp_f64(-1.0, 10.0, 20.0), 10.0);
    assert_eq!(mth::clamped_lerp_f64(2.0, 10.0, 20.0), 20.0);
    assert_eq!(mth::clamped_lerp_f32(0.5, 10.0, 20.0), 15.0);
    assert!(mth::clamped_lerp_f64(f64::NAN, 10.0, 20.0).is_nan());
    assert!(mth::equal_f32(1.0, 1.0 + 0.5e-5));
    assert!(!mth::equal_f64(1.0, 1.0 + 2e-5));
    assert_eq!(mth::positive_modulo_f32(-1.0, 360.0), 359.0);
    assert_eq!(mth::lerp_f32(0.25, 0.0, 100.0), 25.0);
    assert_eq!(mth::lerp2_f64(0.5, 0.5, 0.0, 2.0, 4.0, 6.0), 3.0);
    assert_eq!(mth::lerp_int(0.5, 0, 10), 5);
    assert_eq!(mth::lerp_discrete(0.0, 0, 10), 0);
    assert_eq!(mth::lerp_discrete(1.0, 0, 10), 10);
    assert_eq!(mth::inverse_lerp_f64(15.0, 10.0, 20.0), 0.5);
    assert_eq!(mth::clamped_map_f64(25.0, 10.0, 20.0, 0.0, 100.0), 100.0);
    assert_eq!(mth::map_f32(15.0, 10.0, 20.0, 0.0, 100.0), 50.0);
    assert_eq!(mth::smoothstep(0.0), 0.0);
    assert_eq!(mth::smoothstep(1.0), 1.0);
    assert_eq!(mth::smoothstep(0.5), 0.5);
    assert_eq!(mth::catmullrom(0.0, 0.0, 1.0, 2.0, 3.0), 1.0);
    assert_eq!(mth::triangle_wave(0.0, 4.0), 1.0);
    assert_eq!(mth::length_f64_2(3.0, 4.0), 5.0);
    assert_eq!(mth::length_f32_3(1.0, 2.0, 2.0), 3.0);
    assert_eq!(mth::approach(0.0, 10.0, 3.0), 3.0);
    assert_eq!(mth::approach(10.0, 0.0, -3.0), 7.0);
    assert_eq!(mth::approach_degrees(350.0, 10.0, 5.0), 355.0);
    assert_eq!(mth::rotate_if_necessary(0.0, 90.0, 30.0), 60.0);
    // atan2 approximation vs libm within its design tolerance.
    for (y, x) in [
        (1.0, 1.0),
        (1.0, 0.0),
        (0.0, -1.0),
        (-3.0, 2.0),
        (5.0, -5.0),
    ] {
        let approx = mth::atan2(y, x);
        let exact = y.atan2(x);
        assert!(
            (approx - exact).abs() < 1e-3,
            "atan2({y},{x}) {approx} vs {exact}"
        );
    }
    assert!(mth::atan2(f64::NAN, 1.0).is_nan());
    // fastInvSqrt / fastInvCubeRoot approximations.
    assert!((mth::fast_inv_sqrt(4.0) - 0.5).abs() < 1e-3);
    assert!((mth::fast_inv_cube_root(8.0) - 0.5).abs() < 1e-3);
    // hsv: pure red at hue 0, sat 1, value 1, alpha 255.
    assert_eq!(mth::hsv_to_argb(0.0, 1.0, 1.0, 255), 0xFFFF0000u32 as i32);
    assert_eq!(mth::hsv_to_rgb(0.0, 1.0, 1.0), 0x00FF0000);
    // wobble is deterministic and tiny.
    let w = mth::wobble(10.0);
    assert_eq!(w, mth::wobble(10.0));
    assert!((w - 10.0).abs() <= 5.0e-8);
}

#[test]
fn random_helpers_and_uuid() {
    let mut r = LegacyRandomSource::new(42);
    assert_eq!(mth::next_int(&mut r, 5, 5), 5); // no draw when min>=max
    let mut r = LegacyRandomSource::new(42);
    let v = mth::next_int(&mut r, 0, 99);
    assert_eq!(v, 30); // nextInt(100) first draw, seed 42 reference
    let mut r = LegacyRandomSource::new(42);
    assert_eq!(mth::random_between_inclusive(&mut r, 0, 99), 30);
    let mut r = LegacyRandomSource::new(42);
    let f = mth::next_float(&mut r, 2.0, 4.0);
    assert!((2.0..4.0).contains(&f));
    let mut r = LegacyRandomSource::new(42);
    assert_eq!(mth::next_double(&mut r, 3.0, 3.0), 3.0);
    let mut r = LegacyRandomSource::new(42);
    let (most, least) = mth::create_insecure_uuid(&mut r);
    // Version 4 bits and variant bits forced.
    assert_eq!((most >> 12) & 0xF, 4);
    assert_eq!((least as u64) >> 62, 0b10);
    let mut r = LegacyRandomSource::new(42);
    let n = mth::normal(&mut r, 10.0, 2.0);
    assert!(n.is_finite());
    // outFromOrigin sequences (lambda transcription in reference check).
    assert_eq!(mth::out_from_origin(0, -2, 2), vec![0, 1, -1, 2, -2]);
    assert_eq!(mth::out_from_origin(5, 0, 3), vec![3, 2, 1, 0]);
    assert_eq!(
        mth::out_from_origin_step(0, -4, 4, 2),
        vec![0, 2, -2, 4, -4]
    );
}

#[test]
#[should_panic(expected = "itemCount must be greater")]
fn smallest_square_side_negative_panics() {
    mth::smallest_square_side(-1);
}

#[test]
#[should_panic(expected = "upperBound")]
fn out_from_origin_inverted_panics() {
    mth::out_from_origin(0, 5, -5);
}

#[test]
#[should_panic(expected = "Something went wrong")]
fn hsv_negative_hue_panics() {
    // h = (int)(-0.5*6) % 6 = -3 -> default branch, as Java.
    mth::hsv_to_rgb(-0.5, 1.0, 1.0);
}
