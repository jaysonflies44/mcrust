//! Port of
//! `net/minecraft/world/level/levelgen/XoroshiroRandomSource$XoroshiroPositionalRandomFactory`
//! (implements PositionalRandomFactory) — B2, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30.

use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;
use crate::net::minecraft::world::level::levelgen::random_support;
use crate::net::minecraft::world::level::levelgen::xoroshiro_random_source::XoroshiroRandomSource;

pub struct XoroshiroPositionalRandomFactory {
    seed_lo: i64,
    seed_hi: i64,
}

impl XoroshiroPositionalRandomFactory {
    pub fn new(seed_lo: i64, seed_hi: i64) -> Self {
        Self { seed_lo, seed_hi }
    }
}

impl PositionalRandomFactory for XoroshiroPositionalRandomFactory {
    fn at_xyz(&self, x: i32, y: i32, z: i32) -> Box<dyn RandomSource> {
        let positional_seed = mth::get_seed_xyz(x, y, z);
        let random_seed = positional_seed ^ self.seed_lo;
        Box::new(XoroshiroRandomSource::from_lo_hi(random_seed, self.seed_hi))
    }

    fn from_hash_of_str(&self, name: &str) -> Box<dyn RandomSource> {
        let seed = random_support::seed_from_hash_of(name);
        Box::new(XoroshiroRandomSource::from_seed128(
            seed.xor_lo_hi(self.seed_lo, self.seed_hi),
        ))
    }

    fn from_seed(&self, seed: i64) -> Box<dyn RandomSource> {
        Box::new(XoroshiroRandomSource::from_lo_hi(
            seed ^ self.seed_lo,
            seed ^ self.seed_hi,
        ))
    }

    fn parity_config_string(&self, sb: &mut String) {
        sb.push_str(&format!(
            "seedLo: {}, seedHi: {}",
            self.seed_lo, self.seed_hi
        ));
    }
}
