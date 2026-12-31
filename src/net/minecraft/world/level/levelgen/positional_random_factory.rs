//! Port of `net/minecraft/world/level/levelgen/PositionalRandomFactory`
//! (interface) — B2, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30.
//!
//! Deferred members (dependencies not ported yet):
//! - default `at(BlockPos)` — `net/minecraft/core/BlockPos` NOT_STARTED;
//!   it only forwards to `at(x, y, z)` (`at_xyz` here).
//! - default `fromHashOf(Identifier)` — `net/minecraft/resources/Identifier`
//!   NOT_STARTED; it only forwards to `fromHashOf(name.toString())`
//!   (`from_hash_of_str` here).
//!
//! Overload naming: `at(int,int,int)` → `at_xyz`,
//! `fromHashOf(String)` → `from_hash_of_str`.
//! `parityConfigString(StringBuilder)` → `parity_config_string(&mut String)`.

use crate::net::minecraft::util::random_source::RandomSource;

#[allow(clippy::wrong_self_convention)] // Java fromHashOf/fromSeed are instance methods
pub trait PositionalRandomFactory {
    /// `RandomSource fromHashOf(String name)`
    fn from_hash_of_str(&self, name: &str) -> Box<dyn RandomSource>;
    /// `RandomSource fromSeed(long seed)`
    fn from_seed(&self, seed: i64) -> Box<dyn RandomSource>;
    /// `RandomSource at(int x, int y, int z)`
    fn at_xyz(&self, x: i32, y: i32, z: i32) -> Box<dyn RandomSource>;
    /// `@VisibleForTesting void parityConfigString(StringBuilder sb)`
    fn parity_config_string(&self, sb: &mut String);
}
