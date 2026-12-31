//! Port of `net/minecraft/world/level/levelgen/XoroshiroRandomSource`
//! (implements RandomSource) — B2, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30; `DOUBLE_UNIT` exact value from javap
//! (1.1102230246251565E-16, Vineflower printed a truncated float form).
//!
//! Constructors: `(long)` → `new`, `(Seed128bit)` → `from_seed128`,
//! `(long,long)` → `from_lo_hi`, private `(Xoroshiro128PlusPlus)` →
//! `from_generator` (crate-private here; Java private, used by CODEC).
//! Deferred: `public static final Codec<…> CODEC`, its lambdas
//! `lambda$static$0/1`, and `<clinit>` insofar as it builds CODEC.
//! `consumeCount` is overridden to advance the generator directly
//! (unlike the RandomSource default), as Java.

use crate::java_compat;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::marsaglia_polar_gaussian::MarsagliaPolarGaussian;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;
use crate::net::minecraft::world::level::levelgen::random_support;
use crate::net::minecraft::world::level::levelgen::random_support__seed128bit::Seed128bit;
use crate::net::minecraft::world::level::levelgen::xoroshiro128_plus_plus::Xoroshiro128PlusPlus;
use crate::net::minecraft::world::level::levelgen::xoroshiro_random_source__xoroshiro_positional_random_factory::XoroshiroPositionalRandomFactory;

const FLOAT_UNIT: f32 = 5.9604645e-8;
const DOUBLE_UNIT: f64 = 1.1102230246251565e-16;

pub struct XoroshiroRandomSource {
    random_number_generator: Xoroshiro128PlusPlus,
    gaussian_source: Option<MarsagliaPolarGaussian>,
}

impl XoroshiroRandomSource {
    /// `public XoroshiroRandomSource(long seed)`
    pub fn new(seed: i64) -> Self {
        Self::from_generator(Xoroshiro128PlusPlus::from_seed128(
            random_support::upgrade_seed_to_128bit(seed),
        ))
    }

    /// `public XoroshiroRandomSource(Seed128bit seed)`
    pub fn from_seed128(seed: Seed128bit) -> Self {
        Self::from_generator(Xoroshiro128PlusPlus::from_seed128(seed))
    }

    /// `public XoroshiroRandomSource(long seedLo, long seedHi)`
    pub fn from_lo_hi(seed_lo: i64, seed_hi: i64) -> Self {
        Self::from_generator(Xoroshiro128PlusPlus::new(seed_lo, seed_hi))
    }

    /// Private `XoroshiroRandomSource(Xoroshiro128PlusPlus)`.
    pub(crate) fn from_generator(random_number_generator: Xoroshiro128PlusPlus) -> Self {
        Self {
            random_number_generator,
            gaussian_source: Some(MarsagliaPolarGaussian::new()),
        }
    }

    /// Private `long nextBits(int bits)`: `nextLong() >>> (64 - bits)`.
    fn next_bits(&mut self, bits: i32) -> i64 {
        java_compat::ushr_i64(self.random_number_generator.next_long(), 64 - bits)
    }
}

impl RandomSource for XoroshiroRandomSource {
    fn fork(&mut self) -> Box<dyn RandomSource> {
        // Java evaluates both nextLong() calls left-to-right as arguments.
        let lo = self.random_number_generator.next_long();
        let hi = self.random_number_generator.next_long();
        Box::new(XoroshiroRandomSource::from_lo_hi(lo, hi))
    }

    fn fork_positional(&mut self) -> Box<dyn PositionalRandomFactory> {
        let lo = self.random_number_generator.next_long();
        let hi = self.random_number_generator.next_long();
        Box::new(XoroshiroPositionalRandomFactory::new(lo, hi))
    }

    fn set_seed(&mut self, seed: i64) {
        self.random_number_generator =
            Xoroshiro128PlusPlus::from_seed128(random_support::upgrade_seed_to_128bit(seed));
        if let Some(gaussian) = self.gaussian_source.as_mut() {
            gaussian.reset();
        }
    }

    fn next_int(&mut self) -> i32 {
        java_compat::narrow_i64_to_i32(self.random_number_generator.next_long())
    }

    fn next_int_bound(&mut self, bound: i32) -> i32 {
        assert!(
            bound > 0,
            "IllegalArgumentException: Bound must be positive"
        );
        // Lemire-style bounded sampling exactly as decompiled.
        let mut random_bits = java_compat::to_unsigned_long(self.next_int());
        let mut multiplied = random_bits.wrapping_mul(bound as i64);
        let mut fractional = multiplied & 4294967295;
        if fractional < bound as i64 {
            // Java: Integer.remainderUnsigned(~bound + 1, bound)
            let unbiased_start =
                java_compat::remainder_unsigned_i32((!bound).wrapping_add(1), bound);
            while fractional < unbiased_start as i64 {
                random_bits = java_compat::to_unsigned_long(self.next_int());
                multiplied = random_bits.wrapping_mul(bound as i64);
                fractional = multiplied & 4294967295;
            }
        }
        java_compat::narrow_i64_to_i32(multiplied >> 32)
    }

    fn next_long(&mut self) -> i64 {
        self.random_number_generator.next_long()
    }

    fn next_boolean(&mut self) -> bool {
        (self.random_number_generator.next_long() & 1) != 0
    }

    fn next_float(&mut self) -> f32 {
        self.next_bits(24) as f32 * FLOAT_UNIT
    }

    fn next_double(&mut self) -> f64 {
        self.next_bits(53) as f64 * DOUBLE_UNIT
    }

    fn next_gaussian(&mut self) -> f64 {
        let mut gaussian = self
            .gaussian_source
            .take()
            .expect("gaussianSource present outside next_gaussian");
        let value = gaussian.next_gaussian(self);
        self.gaussian_source = Some(gaussian);
        value
    }

    /// Overridden `consumeCount`: advances the generator directly.
    fn consume_count(&mut self, rounds: i32) {
        for _ in 0..rounds {
            self.random_number_generator.next_long();
        }
    }
}
