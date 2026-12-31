//! Port of `net/minecraft/world/level/levelgen/Xoroshiro128PlusPlus`
//! — B2, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30.
//!
//! Deferred: `public static final Codec<Xoroshiro128PlusPlus> CODEC`
//! (DataFixerUpper serialization, not ported) and its synthetic lambdas
//! `lambda$static$0/1/2`, plus `<clinit>` insofar as it builds CODEC.
//! Constructors: `Xoroshiro128PlusPlus(Seed128bit)` → `from_seed128`,
//! `Xoroshiro128PlusPlus(long,long)` → `new`. The all-zero seed is
//! replaced by (GOLDEN_RATIO_64, SILVER_RATIO_64), as Java.

use crate::net::minecraft::world::level::levelgen::random_support::{
    GOLDEN_RATIO_64, SILVER_RATIO_64,
};
use crate::net::minecraft::world::level::levelgen::random_support__seed128bit::Seed128bit;

pub struct Xoroshiro128PlusPlus {
    seed_lo: i64,
    seed_hi: i64,
}

impl Xoroshiro128PlusPlus {
    /// `Xoroshiro128PlusPlus(long seedLo, long seedHi)`
    pub fn new(seed_lo: i64, seed_hi: i64) -> Self {
        let mut this = Self { seed_lo, seed_hi };
        if (this.seed_lo | this.seed_hi) == 0 {
            this.seed_lo = GOLDEN_RATIO_64;
            this.seed_hi = SILVER_RATIO_64;
        }
        this
    }

    /// `Xoroshiro128PlusPlus(Seed128bit seed)`
    pub fn from_seed128(seed: Seed128bit) -> Self {
        Self::new(seed.seed_lo(), seed.seed_hi())
    }

    /// `public long nextLong()` — xoroshiro128++ step; `Long.rotateLeft`
    /// is `i64::rotate_left`, additions wrap.
    pub fn next_long(&mut self) -> i64 {
        let s0 = self.seed_lo;
        let mut s1 = self.seed_hi;
        let result = s0.wrapping_add(s1).rotate_left(17).wrapping_add(s0);
        s1 ^= s0;
        self.seed_lo = s0.rotate_left(49) ^ s1 ^ s1.wrapping_shl(21);
        self.seed_hi = s1.rotate_left(28);
        result
    }
}
