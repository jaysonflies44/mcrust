//! Port of `net/minecraft/world/level/levelgen/BitRandomSource`
//! (interface extends RandomSource) — B2, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30. Note: Vineflower printed `DOUBLE_MULTIPLIER` as
//! `1.110223E-16F`; javap shows the exact constant
//! `1.1102230246251565E-16d` (= 2^-53), which is what is ported.
//!
//! Rust mapping: the interface's default methods cannot override the
//! supertrait's methods in Rust, so they are free helper functions
//! (`bit_next_int`, …) that implementors call from their `RandomSource`
//! impl. Behaviour and call order are the Java defaults exactly.

use crate::java_compat;
use crate::net::minecraft::util::random_source::RandomSource;

/// `float FLOAT_MULTIPLIER = 5.9604645E-8F` (= 2^-24).
pub const FLOAT_MULTIPLIER: f32 = 5.9604645e-8;
/// `double DOUBLE_MULTIPLIER = 1.1102230246251565E-16` (= 2^-53).
pub const DOUBLE_MULTIPLIER: f64 = 1.1102230246251565e-16;

pub trait BitRandomSource: RandomSource {
    /// `int next(int bits)`
    fn next(&mut self, bits: i32) -> i32;
}

/// Default `nextInt()`: `next(32)`.
pub fn bit_next_int<T: BitRandomSource + ?Sized>(src: &mut T) -> i32 {
    src.next(32)
}

/// Default `nextInt(int bound)` (java.util.Random algorithm).
pub fn bit_next_int_bound<T: BitRandomSource + ?Sized>(src: &mut T, bound: i32) -> i32 {
    assert!(
        bound > 0,
        "IllegalArgumentException: Bound must be positive"
    );
    if bound & bound.wrapping_sub(1) == 0 {
        // (int)((long)bound * next(31) >> 31)
        return java_compat::narrow_i64_to_i32(
            (bound as i64).wrapping_mul(src.next(31) as i64) >> 31,
        );
    }
    loop {
        let sample = src.next(31);
        let modulo = java_compat::rem_i32(sample, bound);
        // Java loop condition: sample - modulo + (bound - 1) < 0 (wrapping)
        if sample
            .wrapping_sub(modulo)
            .wrapping_add(bound.wrapping_sub(1))
            >= 0
        {
            return modulo;
        }
    }
}

/// Default `nextLong()`: upper `next(32)` then lower `next(32)`,
/// `(long)upper << 32` **plus** lower (sign-extended addition, as Java).
pub fn bit_next_long<T: BitRandomSource + ?Sized>(src: &mut T) -> i64 {
    let upper = src.next(32);
    let lower = src.next(32);
    let shifted = (upper as i64) << 32;
    shifted.wrapping_add(lower as i64)
}

/// Default `nextBoolean()`: `next(1) != 0`.
pub fn bit_next_boolean<T: BitRandomSource + ?Sized>(src: &mut T) -> bool {
    src.next(1) != 0
}

/// Default `nextFloat()`: `next(24) * FLOAT_MULTIPLIER`.
pub fn bit_next_float<T: BitRandomSource + ?Sized>(src: &mut T) -> f32 {
    src.next(24) as f32 * FLOAT_MULTIPLIER
}

/// Default `nextDouble()`: `((next(26) << 27) + next(27)) * DOUBLE_MULTIPLIER`.
pub fn bit_next_double<T: BitRandomSource + ?Sized>(src: &mut T) -> f64 {
    let upper = src.next(26);
    let lower = src.next(27);
    let combined = ((upper as i64) << 27).wrapping_add(lower as i64);
    combined as f64 * DOUBLE_MULTIPLIER
}
