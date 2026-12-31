//! Port of `net/minecraft/world/level/levelgen/LegacyRandomSource`
//! (implements BitRandomSource) — B2, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30. The 48-bit LCG of `java.util.Random`.
//!
//! Fields: private constants below; `private final AtomicLong seed` →
//! `AtomicI64`; `private final MarsagliaPolarGaussian gaussianSource` →
//! `Option<…>` taken out during `next_gaussian` (see that class's doc).
//! Java `setSeed`/`next` throw a `ThreadingDetector` exception when the
//! CAS fails (concurrent use); Rust panics with the same identifying
//! message — exception type mapping is Phase 2.9, NOT_STARTED.

use crate::java_compat;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::bit_random_source::{
    bit_next_boolean, bit_next_double, bit_next_float, bit_next_int, bit_next_int_bound,
    bit_next_long, BitRandomSource,
};
use crate::net::minecraft::world::level::levelgen::legacy_random_source__legacy_positional_random_factory::LegacyPositionalRandomFactory;
use crate::net::minecraft::world::level::levelgen::marsaglia_polar_gaussian::MarsagliaPolarGaussian;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;
use std::sync::atomic::{AtomicI64, Ordering};

const MODULUS_BITS: i32 = 48;
const MODULUS_MASK: i64 = 281474976710655;
const MULTIPLIER: i64 = 25214903917;
const INCREMENT: i64 = 11;

pub struct LegacyRandomSource {
    seed: AtomicI64,
    gaussian_source: Option<MarsagliaPolarGaussian>,
}

impl LegacyRandomSource {
    /// `public LegacyRandomSource(long seed)` — field initialisers run
    /// first (seed = AtomicLong(0), gaussianSource = new …(this)), then
    /// `setSeed(seed)`.
    pub fn new(seed: i64) -> Self {
        let mut this = Self {
            seed: AtomicI64::new(0),
            gaussian_source: Some(MarsagliaPolarGaussian::new()),
        };
        this.set_seed(seed);
        this
    }
}

impl BitRandomSource for LegacyRandomSource {
    /// `public int next(int bits)`
    fn next(&mut self, bits: i32) -> i32 {
        let old_seed = self.seed.load(Ordering::SeqCst);
        let new_seed = old_seed.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT) & MODULUS_MASK;
        if self
            .seed
            .compare_exchange(old_seed, new_seed, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            panic!("ThreadingDetector: LegacyRandomSource used from multiple threads");
        }
        java_compat::narrow_i64_to_i32(java_compat::shr_i64(new_seed, MODULUS_BITS - bits))
    }
}

impl RandomSource for LegacyRandomSource {
    fn fork(&mut self) -> Box<dyn RandomSource> {
        Box::new(LegacyRandomSource::new(self.next_long()))
    }

    fn fork_positional(&mut self) -> Box<dyn PositionalRandomFactory> {
        Box::new(LegacyPositionalRandomFactory::new(self.next_long()))
    }

    fn set_seed(&mut self, seed: i64) {
        // Java: compareAndSet(seed.get(), (seed ^ MULTIPLIER) & MASK),
        // throwing the threading exception on failure, then gaussian reset.
        let current = self.seed.load(Ordering::SeqCst);
        let scrambled = (seed ^ MULTIPLIER) & MODULUS_MASK;
        if self
            .seed
            .compare_exchange(current, scrambled, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            panic!("ThreadingDetector: LegacyRandomSource used from multiple threads");
        }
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
        let mut gaussian = self
            .gaussian_source
            .take()
            .expect("gaussianSource present outside next_gaussian");
        let value = gaussian.next_gaussian(self);
        self.gaussian_source = Some(gaussian);
        value
    }

    fn as_legacy_mut(&mut self) -> Option<&mut LegacyRandomSource> {
        Some(self)
    }
}
