//! Port of `net/minecraft/world/level/levelgen/RandomSupport`
//! (final utility class) — B2, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30. Static-only class → module functions/constants; the public
//! no-arg constructor has no Rust counterpart (nothing to construct).
//!
//! Fields: `GOLDEN_RATIO_64`/`SILVER_RATIO_64` constants below;
//! private `MD5_128` (Guava `Hashing.md5()`) is represented by
//! `java_compat::md5`; private `SEED_UNIQUIFIER` AtomicLong is the static
//! below, initialised in `<clinit>` to 8682522807148012.
//! `generateUniqueSeed` XORs with `System.nanoTime()` in Java; Rust has no
//! nanoTime, so wall-clock nanoseconds since the Unix epoch (wrapping to
//! i64) are used — nondeterministic either way, values differ from Java.
//! The synthetic `lambda$generateUniqueSeed$0` is the update function
//! inlined in `generate_unique_seed`.

use crate::java_compat;
use crate::net::minecraft::world::level::levelgen::random_support__seed128bit::Seed128bit;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// `public static final long GOLDEN_RATIO_64`
pub const GOLDEN_RATIO_64: i64 = -7046029254386353131;
/// `public static final long SILVER_RATIO_64`
pub const SILVER_RATIO_64: i64 = 7640891576956012809;

/// Private static `SEED_UNIQUIFIER` (AtomicLong), `<clinit>` value.
static SEED_UNIQUIFIER: AtomicI64 = AtomicI64::new(8682522807148012);

/// `@VisibleForTesting public static long mixStafford13(long z)`
pub fn mix_stafford13(z: i64) -> i64 {
    let z = (z ^ ((z as u64 >> 30) as i64)).wrapping_mul(-4658895280553007687);
    let z = (z ^ ((z as u64 >> 27) as i64)).wrapping_mul(-7723592293110705685);
    z ^ ((z as u64 >> 31) as i64)
}

/// `public static Seed128bit upgradeSeedTo128bitUnmixed(long legacySeed)`
pub fn upgrade_seed_to_128bit_unmixed(legacy_seed: i64) -> Seed128bit {
    let low_bits = legacy_seed ^ SILVER_RATIO_64;
    let high_bits = low_bits.wrapping_add(GOLDEN_RATIO_64);
    Seed128bit::new(low_bits, high_bits)
}

/// `public static Seed128bit upgradeSeedTo128bit(long legacySeed)`
pub fn upgrade_seed_to_128bit(legacy_seed: i64) -> Seed128bit {
    upgrade_seed_to_128bit_unmixed(legacy_seed).mixed()
}

/// `public static Seed128bit seedFromHashOf(String input)`:
/// MD5 of the UTF-8 bytes; `Longs.fromBytes` reads each half big-endian.
pub fn seed_from_hash_of(input: &str) -> Seed128bit {
    let hash = java_compat::md5(input.as_bytes());
    let hash_lo = i64::from_be_bytes(hash[0..8].try_into().expect("8 bytes"));
    let hash_hi = i64::from_be_bytes(hash[8..16].try_into().expect("8 bytes"));
    Seed128bit::new(hash_lo, hash_hi)
}

/// `public static long generateUniqueSeed()`:
/// `SEED_UNIQUIFIER.updateAndGet(c -> c * 1181783497276652981L) ^ nanoTime`.
/// See module doc for the nanoTime substitution.
pub fn generate_unique_seed() -> i64 {
    let uniquifier = SEED_UNIQUIFIER
        .try_update(Ordering::SeqCst, Ordering::SeqCst, |current| {
            Some(current.wrapping_mul(1181783497276652981))
        })
        .expect("update always succeeds")
        .wrapping_mul(1181783497276652981);
    // try_update returns the previous value; Java updateAndGet returns
    // the new one, which is previous * multiplier (wrapping) as above.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0);
    uniquifier ^ nanos
}
