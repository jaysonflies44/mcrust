//! Port of `net/minecraft/world/level/levelgen/synth/Noise` — C3a,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30.
//!
//! `addToVolume(DensityBuffer, DensityVolume, ...)` is deferred with
//! the density volume/buffer classes (point sampling only in C3a);
//! its default loop order (x, then z, then y) is recorded here for
//! C3b: `buffer.addTo(index++, amplitude * get(blockX*xzScale,
//! blockY*yScale, blockZ*xzScale))`.

use crate::net::minecraft::util::interval::Interval;

pub trait Noise {
    fn range(&self) -> Interval;
    /// `get(double x, double y)` (2D)
    fn get_xy(&self, x: f64, y: f64) -> f32;
    /// `get(double x, double y, double z)` (3D)
    fn get_xyz(&self, x: f64, y: f64, z: f64) -> f32;
    /// Class-identity check used by `NoiseStack$Builder.build()`
    /// (`layer.noise.getClass() == PerlinNoise.class`).
    fn is_perlin_noise(&self) -> bool {
        false
    }
    /// Class-identity check for `SmearedPerlinNoise.class`.
    fn is_smeared_perlin_noise(&self) -> bool {
        false
    }
}
