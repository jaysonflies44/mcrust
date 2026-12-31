//! Port of `net/minecraft/world/level/levelgen/SingleThreadedRandomSource`
//! (implements BitRandomSource) — B2, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30. Same 48-bit LCG stream as LegacyRandomSource, plain
//! `long seed` field, lazily-created nullable gaussianSource (created on
//! first `nextGaussian`, reset by `setSeed` only if it exists).

use crate::java_compat;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::bit_random_source::{
    bit_next_boolean, bit_next_double, bit_next_float, bit_next_int, bit_next_int_bound,
    bit_next_long, BitRandomSource,
};
use crate::net::minecraft::world::level::levelgen::legacy_random_source__legacy_positional_random_factory::LegacyPositionalRandomFactory;
use crate::net::minecraft::world::level::levelgen::marsaglia_polar_gaussian::MarsagliaPolarGaussian;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;

const MODULUS_BITS: i32 = 48;
const MODULUS_MASK: i64 = 281474976710655;
const MULTIPLIER: i64 = 25214903917;
const INCREMENT: i64 = 11;

pub struct SingleThreadedRandomSource {
    seed: i64,
    gaussian_source: Option<MarsagliaPolarGaussian>,
}

impl SingleThreadedRandomSource {
    /// `public SingleThreadedRandomSource(long seed)` → `setSeed(seed)`
    /// (gaussianSource still null at that point).
    pub fn new(seed: i64) -> Self {
        let mut this = Self {
            seed: 0,
            gaussian_source: None,
        };
        this.set_seed(seed);
        this
    }
}

impl BitRandomSource for SingleThreadedRandomSource {
    fn next(&mut self, bits: i32) -> i32 {
        let new_seed = self.seed.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT) & MODULUS_MASK;
        self.seed = new_seed;
        java_compat::narrow_i64_to_i32(java_compat::shr_i64(new_seed, MODULUS_BITS - bits))
    }
}

impl RandomSource for SingleThreadedRandomSource {
    fn fork(&mut self) -> Box<dyn RandomSource> {
        Box::new(SingleThreadedRandomSource::new(self.next_long()))
    }

    fn fork_positional(&mut self) -> Box<dyn PositionalRandomFactory> {
        Box::new(LegacyPositionalRandomFactory::new(self.next_long()))
    }

    fn set_seed(&mut self, seed: i64) {
        self.seed = (seed ^ MULTIPLIER) & MODULUS_MASK;
        if let Some(gaussian) = self.gaussian_source.as_mut() {
            gaussian.reset();
        }
    }

    fn next_int(&mut self) -> i32 {
        bit_next_int(self)
    }
    fn next_int_bound(&mut self, bound: i32) -> i32 {
        bit_next_int_bound(self, bound)
    }
    fn next_long(&mut self) -> i64 {
        bit_next_long(self)
    }
    fn next_boolean(&mut self) -> bool {
        bit_next_boolean(self)
    }
    fn next_float(&mut self) -> f32 {
        bit_next_float(self)
    }
    fn next_double(&mut self) -> f64 {
        bit_next_double(self)
    }

    fn next_gaussian(&mut self) -> f64 {
        // Java lazily creates gaussianSource bound to this.
        let mut gaussian = self.gaussian_source.take().unwrap_or_default();
        let value = gaussian.next_gaussian(self);
        self.gaussian_source = Some(gaussian);
        value
    }
}
