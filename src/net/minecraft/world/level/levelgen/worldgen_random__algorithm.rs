//! Port of `net/minecraft/world/level/levelgen/WorldgenRandom$Algorithm`
//! (enum) — B2, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30. Constants in declaration order: `LEGACY`
//! (LegacyRandomSource::new), `XOROSHIRO` (XoroshiroRandomSource::new);
//! the private `LongFunction<RandomSource> constructor` field is the
//! match in `new_instance`. Enum `values()`/`valueOf(String)` ported;
//! `valueOf` panics on an unknown name (Java IllegalArgumentException).
//! Synthetic `$VALUES`/`$values()` are represented by `values()`.

use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;
use crate::net::minecraft::world::level::levelgen::xoroshiro_random_source::XoroshiroRandomSource;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Algorithm {
    Legacy,
    Xoroshiro,
}

impl Algorithm {
    /// Enum `values()` in declaration order.
    pub fn values() -> [Algorithm; 2] {
        [Algorithm::Legacy, Algorithm::Xoroshiro]
    }

    /// Enum `valueOf(String name)`.
    pub fn value_of(name: &str) -> Algorithm {
        match name {
            "LEGACY" => Algorithm::Legacy,
            "XOROSHIRO" => Algorithm::Xoroshiro,
            _ => panic!(
                "IllegalArgumentException: No enum constant \
                 net.minecraft.world.level.levelgen.WorldgenRandom.Algorithm.{name}"
            ),
        }
    }

    /// Enum `name()`.
    pub fn name(&self) -> &'static str {
        match self {
            Algorithm::Legacy => "LEGACY",
            Algorithm::Xoroshiro => "XOROSHIRO",
        }
    }

    /// Enum `ordinal()`.
    pub fn ordinal(&self) -> i32 {
        match self {
            Algorithm::Legacy => 0,
            Algorithm::Xoroshiro => 1,
        }
    }

    /// `public RandomSource newInstance(long seed)`
    pub fn new_instance(&self, seed: i64) -> Box<dyn RandomSource> {
        match self {
            Algorithm::Legacy => Box::new(LegacyRandomSource::new(seed)),
            Algorithm::Xoroshiro => Box::new(XoroshiroRandomSource::new(seed)),
        }
    }
}
