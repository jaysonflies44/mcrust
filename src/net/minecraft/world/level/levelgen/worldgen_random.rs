//! Port of `net/minecraft/world/level/levelgen/WorldgenRandom`
//! (extends LegacyRandomSource) — B2, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30 (javap verified `seedSlimeChunk` int/long promotion order).
//!
//! Rust mapping: inheritance → composition. Java `WorldgenRandom` calls
//! `super(0L)` then delegates: `fork`/`forkPositional`/`setSeed` go to
//! the wrapped `randomSource`; `next(bits)` counts calls and either
//! delegates to a wrapped LegacyRandomSource's `next` or takes the top
//! bits of `nextLong()`. The superclass seed state is unobservable
//! (every entry point is overridden), so it is not stored; the inherited
//! `nextGaussian` draws through this class's `nextDouble` →
//! BitRandomSource default → overridden `next`, which is replicated by
//! holding a MarsagliaPolarGaussian here and feeding it `self`.
//! `setSeed` is `synchronized` in Java; Rust `&mut self` gives the same
//! exclusion for safe callers. Its null check on `randomSource` (the
//! field is set after `super(0L)`, during which virtual dispatch could
//! in principle reach it) has no Rust counterpart: the delegate always
//! exists here.
//!
//! Note `getCount` counts `next(bits)` calls only — e.g. `nextLong`
//! through the BitRandomSource default counts 2, `nextGaussian` counts
//! however many `nextDouble` draws it makes (4 per pair of doubles).

use crate::java_compat;
use crate::net::minecraft::util::random_source::{self, RandomSource};
use crate::net::minecraft::world::level::levelgen::bit_random_source::{
    bit_next_boolean, bit_next_double, bit_next_float, bit_next_int, bit_next_int_bound,
    bit_next_long, BitRandomSource,
};
use crate::net::minecraft::world::level::levelgen::marsaglia_polar_gaussian::MarsagliaPolarGaussian;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;

pub struct WorldgenRandom {
    // private final RandomSource randomSource
    random_source: Box<dyn RandomSource>,
    // private int count
    count: i32,
    // Inherited LegacyRandomSource.gaussianSource (bound to this).
    gaussian_source: Option<MarsagliaPolarGaussian>,
}

impl WorldgenRandom {
    /// `public WorldgenRandom(RandomSource randomSource)`
    pub fn new(random_source: Box<dyn RandomSource>) -> Self {
        Self {
            random_source,
            count: 0,
            gaussian_source: Some(MarsagliaPolarGaussian::new()),
        }
    }

    /// `public int getCount()`
    pub fn get_count(&self) -> i32 {
        self.count
    }

    /// `public long setDecorationSeed(long seed, int chunkX, int chunkZ)`
    pub fn set_decoration_seed(&mut self, seed: i64, chunk_x: i32, chunk_z: i32) -> i64 {
        self.set_seed(seed);
        let x_scale = self.next_long() | 1;
        let z_scale = self.next_long() | 1;
        let result = (chunk_x as i64)
            .wrapping_mul(x_scale)
            .wrapping_add((chunk_z as i64).wrapping_mul(z_scale))
            ^ seed;
        self.set_seed(result);
        result
    }

    /// `public void setFeatureSeed(long seed, int index, int step)`:
    /// `seed + index + 10000 * step` (int math for the last term).
    pub fn set_feature_seed(&mut self, seed: i64, index: i32, step: i32) {
        let result = seed
            .wrapping_add(index as i64)
            .wrapping_add(10000i32.wrapping_mul(step) as i64);
        self.set_seed(result);
    }

    /// `public void setLargeFeatureSeed(long seed, int chunkX, int chunkZ)`
    pub fn set_large_feature_seed(&mut self, seed: i64, chunk_x: i32, chunk_z: i32) {
        self.set_seed(seed);
        let x_scale = self.next_long();
        let z_scale = self.next_long();
        let result =
            (chunk_x as i64).wrapping_mul(x_scale) ^ (chunk_z as i64).wrapping_mul(z_scale) ^ seed;
        self.set_seed(result);
    }

    /// `public void setLargeFeatureWithSalt(long seed, int x, int z, int blend)`
    pub fn set_large_feature_with_salt(&mut self, seed: i64, x: i32, z: i32, blend: i32) {
        let result = (x as i64)
            .wrapping_mul(341873128712)
            .wrapping_add((z as i64).wrapping_mul(132897987541))
            .wrapping_add(seed)
            .wrapping_add(blend as i64);
        self.set_seed(result);
    }

    /// Static `seedSlimeChunk(int x, int z, long seed, long salt)`.
    /// Promotion order verified in bytecode: `x*x*4987142` and
    /// `x*5947611` and `z*389711` are int math widened after;
    /// `(long)(z*z) * 4392871L` is long math; the whole sum XORs salt.
    pub fn seed_slime_chunk(x: i32, z: i32, seed: i64, salt: i64) -> Box<dyn RandomSource> {
        let mixed = seed
            .wrapping_add(x.wrapping_mul(x).wrapping_mul(4987142) as i64)
            .wrapping_add(x.wrapping_mul(5947611) as i64)
            .wrapping_add((z.wrapping_mul(z) as i64).wrapping_mul(4392871))
            .wrapping_add(z.wrapping_mul(389711) as i64)
            ^ salt;
        random_source::create_thread_local_instance_with_seed(mixed)
    }
}

impl BitRandomSource for WorldgenRandom {
    /// `public int next(int bits)`: counts, then delegates.
    fn next(&mut self, bits: i32) -> i32 {
        self.count = self.count.wrapping_add(1);
        if let Some(legacy) = self.random_source.as_legacy_mut() {
            legacy.next(bits)
        } else {
            java_compat::narrow_i64_to_i32(java_compat::ushr_i64(
                self.random_source.next_long(),
                64 - bits,
            ))
        }
    }
}

impl RandomSource for WorldgenRandom {
    fn fork(&mut self) -> Box<dyn RandomSource> {
        self.random_source.fork()
    }

    fn fork_positional(&mut self) -> Box<dyn PositionalRandomFactory> {
        self.random_source.fork_positional()
    }

    /// `public synchronized void setSeed(long seed)` — delegates; does
    /// not reset this class's gaussian source (Java: the superclass
    /// gaussianSource is not reset by this override either, since
    /// LegacyRandomSource.setSeed is not called).
    fn set_seed(&mut self, seed: i64) {
        self.random_source.set_seed(seed);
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

    /// Inherited `nextGaussian` (LegacyRandomSource's, bound to this).
    fn next_gaussian(&mut self) -> f64 {
        let mut gaussian = self
            .gaussian_source
            .take()
            .expect("gaussianSource present outside next_gaussian");
        let value = gaussian.next_gaussian(self);
        self.gaussian_source = Some(gaussian);
        value
    }
}
