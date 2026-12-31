//! Port of `net/minecraft/util/RandomSource` (interface) — B2, TESTED_PARTIAL.
//!
//! Decompiled individually with Vineflower 1.12.0 + bytecode-checked
//! (tools/classfile.py member counts; javap constants) 2026-12-30.
//! Ledger: port-ledger.json member accounting for this class.
//!
//! Rust mapping: Java interface → trait. Overloads get type suffixes
//! (`nextInt()` → `next_int`, `nextInt(int)` → `next_int_bound`,
//! `nextInt(int,int)` → `next_int_origin_bound`, `triangle` →
//! `triangle_f64`/`triangle_f32`). Static factory methods are free
//! functions in this module (`create`, `create_with_seed`, …) returning
//! `Box<dyn RandomSource>` where Java returns the interface type.
//! Java IllegalArgumentException surfaces as a panic with the original
//! message (Phase 2.9 exception mapping NOT_STARTED).
//!
//! Deferred/different: `createThreadLocalInstance()` seeds from Netty
//! `ThreadLocalRandom` in Java; here it seeds from
//! `RandomSupport::generate_unique_seed` (both nondeterministic; stream
//! differs). See KNOWN_DIFFERENCES.md.

use crate::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;
use crate::net::minecraft::world::level::levelgen::random_support;
use crate::net::minecraft::world::level::levelgen::single_threaded_random_source::SingleThreadedRandomSource;
use crate::net::minecraft::world::level::levelgen::thread_safe_legacy_random_source::ThreadSafeLegacyRandomSource;

/// `@Deprecated public static final double GAUSSIAN_SPREAD_FACTOR = 2.297`.
pub const GAUSSIAN_SPREAD_FACTOR: f64 = 2.297;

pub trait RandomSource {
    /// `RandomSource fork()`
    fn fork(&mut self) -> Box<dyn RandomSource>;
    /// `PositionalRandomFactory forkPositional()`
    fn fork_positional(&mut self) -> Box<dyn PositionalRandomFactory>;
    /// `void setSeed(long)`
    fn set_seed(&mut self, seed: i64);
    /// `int nextInt()`
    fn next_int(&mut self) -> i32;
    /// `int nextInt(int bound)` — bound must be positive.
    fn next_int_bound(&mut self, bound: i32) -> i32;
    /// `long nextLong()`
    fn next_long(&mut self) -> i64;
    /// `boolean nextBoolean()`
    fn next_boolean(&mut self) -> bool;
    /// `float nextFloat()` in [0, 1)
    fn next_float(&mut self) -> f32;
    /// `double nextDouble()` in [0, 1)
    fn next_double(&mut self) -> f64;
    /// `double nextGaussian()`
    fn next_gaussian(&mut self) -> f64;

    /// Default `nextIntBetweenInclusive(min, maxInclusive)`:
    /// `nextInt(maxInclusive - min + 1) + min` with wrapping int math.
    fn next_int_between_inclusive(&mut self, min: i32, max_inclusive: i32) -> i32 {
        self.next_int_bound(max_inclusive.wrapping_sub(min).wrapping_add(1))
            .wrapping_add(min)
    }

    /// Default `triangle(double mean, double spread)`.
    fn triangle_f64(&mut self, mean: f64, spread: f64) -> f64 {
        mean + spread * (self.next_double() - self.next_double())
    }

    /// Default `triangle(float mean, float spread)`.
    fn triangle_f32(&mut self, mean: f32, spread: f32) -> f32 {
        mean + spread * (self.next_float() - self.next_float())
    }

    /// Default `consumeCount(int rounds)`: calls `nextInt()` rounds times
    /// (no-op for rounds <= 0, as the Java for-loop).
    fn consume_count(&mut self, rounds: i32) {
        for _ in 0..rounds {
            self.next_int();
        }
    }

    /// Default `nextInt(int origin, int bound)`.
    fn next_int_origin_bound(&mut self, origin: i32, bound: i32) -> i32 {
        assert!(
            origin < bound,
            "IllegalArgumentException: bound - origin is non positive"
        );
        origin.wrapping_add(self.next_int_bound(bound.wrapping_sub(origin)))
    }

    /// Rust-only downcast hook for `WorldgenRandom.next`'s Java
    /// `instanceof LegacyRandomSource` check. Not a Java member.
    fn as_legacy_mut(&mut self) -> Option<&mut LegacyRandomSource> {
        None
    }
}

/// Static `create()`: `create(RandomSupport.generateUniqueSeed())`.
pub fn create() -> Box<dyn RandomSource> {
    create_with_seed(random_support::generate_unique_seed())
}

/// Static `@Deprecated createThreadSafe()`.
pub fn create_thread_safe() -> Box<dyn RandomSource> {
    Box::new(ThreadSafeLegacyRandomSource::new(
        random_support::generate_unique_seed(),
    ))
}

/// Static `create(long seed)`: a `LegacyRandomSource`.
pub fn create_with_seed(seed: i64) -> Box<dyn RandomSource> {
    Box::new(LegacyRandomSource::new(seed))
}

/// Static `createThreadLocalInstance()`. Java seeds from Netty
/// `ThreadLocalRandom.current().nextLong()`; see module doc difference.
pub fn create_thread_local_instance() -> Box<dyn RandomSource> {
    Box::new(SingleThreadedRandomSource::new(
        random_support::generate_unique_seed(),
    ))
}

/// Static `createThreadLocalInstance(long seed)`.
pub fn create_thread_local_instance_with_seed(seed: i64) -> Box<dyn RandomSource> {
    Box::new(SingleThreadedRandomSource::new(seed))
}
