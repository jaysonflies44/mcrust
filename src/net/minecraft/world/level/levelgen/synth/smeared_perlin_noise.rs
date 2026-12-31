//! Port of `net/minecraft/world/level/levelgen/synth/SmearedPerlinNoise`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30. Deprecated in OG; used by
//! BlendedNoise (old_blended_noise). `addToVolume` deferred with the
//! density volume classes.

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::synth::gradient_noise::GradientNoise;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;
use crate::net::minecraft::world::level::levelgen::synth::perlin_noise::PerlinNoise;

#[derive(Debug, Clone)]
pub struct SmearedPerlinNoise {
    pub base: PerlinNoise,
    pub fudge_y_scale: f64,
}

impl SmearedPerlinNoise {
    pub const SHIFT_UP_EPSILON: f32 = 1.0E-7;

    pub fn new(random: &mut dyn RandomSource, fudge_y_scale: f64) -> SmearedPerlinNoise {
        SmearedPerlinNoise {
            base: PerlinNoise::new(random),
            fudge_y_scale,
        }
    }

    /// static `range(double fudgeYScale)`
    pub fn range_for(fudge_y_scale: f64) -> Interval {
        Interval::of_symmetric((fudge_y_scale.abs() + 2.0) as f32)
    }

    fn compute_fudge_y(&self, original_y: f64, relative_y: f64) -> f64 {
        let fudge_limit = if original_y >= 0.0 && original_y < relative_y {
            original_y
        } else {
            relative_y
        };
        mth::floor_f64(
            fudge_limit / self.fudge_y_scale + SmearedPerlinNoise::SHIFT_UP_EPSILON as f64,
        ) as f64
            * self.fudge_y_scale
    }

    pub fn parity_config_string(&self, sb: &mut String) {
        self.base.parity_config_string(sb);
    }
}

impl Noise for SmearedPerlinNoise {
    fn range(&self) -> Interval {
        SmearedPerlinNoise::range_for(self.fudge_y_scale)
    }

    fn get_xy(&self, x: f64, y: f64) -> f32 {
        // Inherited PerlinNoise.get(x, y): get(wrap(x), 0, wrap(y))
        // with virtual dispatch to the smeared get_xyz.
        self.get_xyz(GradientNoise::wrap(x), 0.0, GradientNoise::wrap(y))
    }

    fn get_xyz(&self, x_in: f64, y_in: f64, z_in: f64) -> f32 {
        let x = GradientNoise::wrap(x_in) + self.base.base.offset_x;
        let y = GradientNoise::wrap(y_in) + self.base.base.offset_y;
        let z = GradientNoise::wrap(z_in) + self.base.base.offset_z;
        let floor_x = mth::floor_f64(x);
        let floor_y = mth::floor_f64(y);
        let floor_z = mth::floor_f64(z);
        let relative_x = (x - floor_x as f64) as f32;
        let relative_y = y - floor_y as f64;
        let relative_z = (z - floor_z as f64) as f32;
        let fudged_relative_y = (relative_y - self.compute_fudge_y(y_in, relative_y)) as f32;
        self.base.sample_and_lerp(
            floor_x,
            floor_y,
            floor_z,
            relative_x,
            fudged_relative_y,
            relative_z,
            relative_y as f32,
        )
    }

    fn is_smeared_perlin_noise(&self) -> bool {
        true
    }
}
