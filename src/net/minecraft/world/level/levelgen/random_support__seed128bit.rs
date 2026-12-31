//! Port of `net/minecraft/world/level/levelgen/RandomSupport$Seed128bit`
//! (record) — B2, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30. Record components `seedLo`, `seedHi` are private fields
//! with `seed_lo()`/`seed_hi()` accessors (Java `seedLo()`/`seedHi()`).
//! Overloads: `xor(long,long)` → `xor_lo_hi`, `xor(Seed128bit)` →
//! `xor_seed`. Record `equals` is derived `PartialEq`; record `toString`
//! follows the standard record format `Seed128bit[seedLo=…, seedHi=…]`
//! via `Display`. Record `hashCode` exact algorithm is deferred
//! (ObjectMethods bootstrap; not verified) — `Hash` is derived for Rust
//! collections only and is not claimed to match Java.

use crate::net::minecraft::world::level::levelgen::random_support;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Seed128bit {
    seed_lo: i64,
    seed_hi: i64,
}

impl Seed128bit {
    /// Canonical record constructor `Seed128bit(long, long)`.
    pub fn new(seed_lo: i64, seed_hi: i64) -> Self {
        Self { seed_lo, seed_hi }
    }

    /// Record accessor `seedLo()`.
    pub fn seed_lo(&self) -> i64 {
        self.seed_lo
    }

    /// Record accessor `seedHi()`.
    pub fn seed_hi(&self) -> i64 {
        self.seed_hi
    }

    /// `xor(long lo, long hi)`
    pub fn xor_lo_hi(&self, lo: i64, hi: i64) -> Self {
        Self::new(self.seed_lo ^ lo, self.seed_hi ^ hi)
    }

    /// `xor(Seed128bit other)`
    pub fn xor_seed(&self, other: &Seed128bit) -> Self {
        self.xor_lo_hi(other.seed_lo, other.seed_hi)
    }

    /// `mixed()`: Stafford13-mix both halves.
    pub fn mixed(&self) -> Self {
        Self::new(
            random_support::mix_stafford13(self.seed_lo),
            random_support::mix_stafford13(self.seed_hi),
        )
    }
}

impl fmt::Display for Seed128bit {
    /// Record `toString()`: `Seed128bit[seedLo=<lo>, seedHi=<hi>]`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Seed128bit[seedLo={}, seedHi={}]",
            self.seed_lo, self.seed_hi
        )
    }
}
