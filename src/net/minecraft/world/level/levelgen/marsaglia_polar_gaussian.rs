//! Port of `net/minecraft/world/level/levelgen/MarsagliaPolarGaussian`
//! — B2, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30.
//!
//! Rust mapping difference (documented, behaviour-preserving): the Java
//! `public final RandomSource randomSource` field is a back-reference to
//! the owning random source (self-reference). Rust cannot store that
//! without unsafe/shared ownership, so the source is passed to
//! `next_gaussian(&mut self, random)` instead; owners temporarily take
//! this struct out, call it with themselves, and put it back. The field
//! is therefore represented, not stored. `Math.sqrt/log` map to
//! `f64::sqrt/ln` (libm results may differ from Java's by <1 ulp; see
//! KNOWN_DIFFERENCES.md).

use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;

pub struct MarsagliaPolarGaussian {
    // Java: private double nextNextGaussian
    next_next_gaussian: f64,
    // Java: private boolean haveNextNextGaussian
    have_next_next_gaussian: bool,
}

impl MarsagliaPolarGaussian {
    /// Java constructor takes the owning `RandomSource`; see module doc.
    /// Java field defaults: nextNextGaussian = 0.0, haveNext = false.
    pub fn new() -> Self {
        Self {
            next_next_gaussian: 0.0,
            have_next_next_gaussian: false,
        }
    }

    /// `void reset()`
    pub fn reset(&mut self) {
        self.have_next_next_gaussian = false;
    }

    /// `double nextGaussian()` drawing from `random` (the Java
    /// `randomSource` field).
    pub fn next_gaussian(&mut self, random: &mut dyn RandomSource) -> f64 {
        if self.have_next_next_gaussian {
            self.have_next_next_gaussian = false;
            return self.next_next_gaussian;
        }
        let (x, y, radius_squared) = loop {
            let x = 2.0 * random.next_double() - 1.0;
            let y = 2.0 * random.next_double() - 1.0;
            let radius_squared = mth::square_f64(x) + mth::square_f64(y);
            if !(radius_squared >= 1.0 || radius_squared == 0.0) {
                break (x, y, radius_squared);
            }
        };
        let multiplier = (-2.0 * radius_squared.ln() / radius_squared).sqrt();
        self.next_next_gaussian = y * multiplier;
        self.have_next_next_gaussian = true;
        x * multiplier
    }
}

impl Default for MarsagliaPolarGaussian {
    fn default() -> Self {
        Self::new()
    }
}
