//! Port of
//! `net/minecraft/world/level/levelgen/LegacyRandomSource$LegacyPositionalRandomFactory`
//! (implements PositionalRandomFactory) — B2, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30. `fromHashOf(String)` uses Java `String.hashCode()`
//! (UTF-16 units, `java_compat::string_hash_code`), sign-extended to long
//! before the XOR, exactly as Java.

use crate::java_compat;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;

pub struct LegacyPositionalRandomFactory {
    // private final long seed
    seed: i64,
}

impl LegacyPositionalRandomFactory {
    pub fn new(seed: i64) -> Self {
        Self { seed }
    }
}

impl PositionalRandomFactory for LegacyPositionalRandomFactory {
    fn at_xyz(&self, x: i32, y: i32, z: i32) -> Box<dyn RandomSource> {
        let positional_seed = mth::get_seed_xyz(x, y, z);
        let random_seed = positional_seed ^ self.seed;
        Box::new(LegacyRandomSource::new(random_seed))
    }

    fn from_hash_of_str(&self, name: &str) -> Box<dyn RandomSource> {
        let positional_seed = java_compat::string_hash_code(name);
        Box::new(LegacyRandomSource::new(positional_seed as i64 ^ self.seed))
    }

    fn from_seed(&self, seed: i64) -> Box<dyn RandomSource> {
        Box::new(LegacyRandomSource::new(seed))
    }

    fn parity_config_string(&self, sb: &mut String) {
        sb.push_str(&format!("LegacyPositionalRandomFactory{{{}}}", self.seed));
    }
}
