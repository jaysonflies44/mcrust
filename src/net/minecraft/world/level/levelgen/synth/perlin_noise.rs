//! Port of `net/minecraft/world/level/levelgen/synth/PerlinNoise` —
//! C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30. `addToVolume` deferred with the
//! density volume classes (its per-cell gradient caching is
//! value-identical to repeated `get_xyz`; see Noise).

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::synth::gradient_noise::GradientNoise;
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;
use crate::net::minecraft::world::level::levelgen::synth::noise_utils;

#[derive(Debug, Clone)]
pub struct PerlinNoise {
    pub base: GradientNoise,
}

impl PerlinNoise {
    /// `PerlinNoise.RANGE = Interval.ofSymmetric(2.0F)`
    pub fn range_const() -> Interval {
        Interval::of_symmetric(2.0)
    }
    pub const STANDARD_DEVIATION: f64 = 0.2702247831245211;

    pub fn new(random: &mut dyn RandomSource) -> PerlinNoise {
        PerlinNoise {
            base: GradientNoise::new(random),
        }
    }

    pub fn noise_with_derivative(
        &self,
        x_in: f64,
        y_in: f64,
        z_in: f64,
        derivative_out: &mut [f32; 3],
    ) -> f32 {
        let x = GradientNoise::wrap(x_in) + self.base.offset_x;
        let y = GradientNoise::wrap(y_in) + self.base.offset_y;
        let z = GradientNoise::wrap(z_in) + self.base.offset_z;
        let floor_x = mth::floor_f64(x);
        let floor_y = mth::floor_f64(y);
        let floor_z = mth::floor_f64(z);
        let relative_x = (x - floor_x as f64) as f32;
        let relative_y = (y - floor_y as f64) as f32;
        let relative_z = (z - floor_z as f64) as f32;
        self.sample_with_derivative(
            floor_x,
            floor_y,
            floor_z,
            relative_x,
            relative_y,
            relative_z,
            derivative_out,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn sample_and_lerp(
        &self,
        x: i32,
        y: i32,
        z: i32,
        relative_x: f32,
        relative_y: f32,
        relative_z: f32,
        original_relative_y: f32,
    ) -> f32 {
        let x0 = self.base.permute(x);
        let x1 = self.base.permute(x + 1);
        let xy00 = self.base.permute(x0 + y);
        let xy01 = self.base.permute(x0 + y + 1);
        let xy10 = self.base.permute(x1 + y);
        let xy11 = self.base.permute(x1 + y + 1);
        let d000 = GradientNoise::grad_dot(
            self.base.permute(xy00 + z),
            relative_x,
            relative_y,
            relative_z,
        );
        let d100 = GradientNoise::grad_dot(
            self.base.permute(xy10 + z),
            relative_x - 1.0,
            relative_y,
            relative_z,
        );
        let d010 = GradientNoise::grad_dot(
            self.base.permute(xy01 + z),
            relative_x,
            relative_y - 1.0,
            relative_z,
        );
        let d110 = GradientNoise::grad_dot(
            self.base.permute(xy11 + z),
            relative_x - 1.0,
            relative_y - 1.0,
            relative_z,
        );
        let d001 = GradientNoise::grad_dot(
            self.base.permute(xy00 + z + 1),
            relative_x,
            relative_y,
            relative_z - 1.0,
        );
        let d101 = GradientNoise::grad_dot(
            self.base.permute(xy10 + z + 1),
            relative_x - 1.0,
            relative_y,
            relative_z - 1.0,
        );
        let d011 = GradientNoise::grad_dot(
            self.base.permute(xy01 + z + 1),
            relative_x,
            relative_y - 1.0,
            relative_z - 1.0,
        );
        let d111 = GradientNoise::grad_dot(
            self.base.permute(xy11 + z + 1),
            relative_x - 1.0,
            relative_y - 1.0,
            relative_z - 1.0,
        );
        let x_alpha = mth::smoothstep(relative_x);
        let y_alpha = mth::smoothstep(original_relative_y);
        let z_alpha = mth::smoothstep(relative_z);
        mth::lerp3_f32(
            x_alpha, y_alpha, z_alpha, d000, d100, d010, d110, d001, d101, d011, d111,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn sample_with_derivative(
        &self,
        x: i32,
        y: i32,
        z: i32,
        xr: f32,
        yr: f32,
        zr: f32,
        derivative_out: &mut [f32; 3],
    ) -> f32 {
        let x0 = self.base.permute(x);
        let x1 = self.base.permute(x + 1);
        let xy00 = self.base.permute(x0 + y);
        let xy01 = self.base.permute(x0 + y + 1);
        let xy10 = self.base.permute(x1 + y);
        let xy11 = self.base.permute(x1 + y + 1);
        let g000 = self.base.permute_to_grad(xy00 + z);
        let g100 = self.base.permute_to_grad(xy10 + z);
        let g010 = self.base.permute_to_grad(xy01 + z);
        let g110 = self.base.permute_to_grad(xy11 + z);
        let g001 = self.base.permute_to_grad(xy00 + z + 1);
        let g101 = self.base.permute_to_grad(xy10 + z + 1);
        let g011 = self.base.permute_to_grad(xy01 + z + 1);
        let g111 = self.base.permute_to_grad(xy11 + z + 1);
        let d000 = g000.dot(xr, yr, zr);
        let d100 = g100.dot(xr - 1.0, yr, zr);
        let d010 = g010.dot(xr, yr - 1.0, zr);
        let d110 = g110.dot(xr - 1.0, yr - 1.0, zr);
        let d001 = g001.dot(xr, yr, zr - 1.0);
        let d101 = g101.dot(xr - 1.0, yr, zr - 1.0);
        let d011 = g011.dot(xr, yr - 1.0, zr - 1.0);
        let d111 = g111.dot(xr - 1.0, yr - 1.0, zr - 1.0);
        let x_alpha = mth::smoothstep(xr);
        let y_alpha = mth::smoothstep(yr);
        let z_alpha = mth::smoothstep(zr);
        let d1x = mth::lerp3_f32(
            x_alpha,
            y_alpha,
            z_alpha,
            g000.x as f32,
            g100.x as f32,
            g010.x as f32,
            g110.x as f32,
            g001.x as f32,
            g101.x as f32,
            g011.x as f32,
            g111.x as f32,
        );
        let d1y = mth::lerp3_f32(
            x_alpha,
            y_alpha,
            z_alpha,
            g000.y as f32,
            g100.y as f32,
            g010.y as f32,
            g110.y as f32,
            g001.y as f32,
            g101.y as f32,
            g011.y as f32,
            g111.y as f32,
        );
        let d1z = mth::lerp3_f32(
            x_alpha,
            y_alpha,
            z_alpha,
            g000.z as f32,
            g100.z as f32,
            g010.z as f32,
            g110.z as f32,
            g001.z as f32,
            g101.z as f32,
            g011.z as f32,
            g111.z as f32,
        );
        let d2x = mth::lerp2_f32(
            y_alpha,
            z_alpha,
            d100 - d000,
            d110 - d010,
            d101 - d001,
            d111 - d011,
        );
        let d2y = mth::lerp2_f32(
            z_alpha,
            x_alpha,
            d010 - d000,
            d011 - d001,
            d110 - d100,
            d111 - d101,
        );
        let d2z = mth::lerp2_f32(
            x_alpha,
            y_alpha,
            d001 - d000,
            d101 - d100,
            d011 - d010,
            d111 - d110,
        );
        let x_sd = mth::smoothstep_derivative(xr);
        let y_sd = mth::smoothstep_derivative(yr);
        let z_sd = mth::smoothstep_derivative(zr);
        derivative_out[0] += d1x + x_sd * d2x;
        derivative_out[1] += d1y + y_sd * d2y;
        derivative_out[2] += d1z + z_sd * d2z;
        mth::lerp3_f32(
            x_alpha, y_alpha, z_alpha, d000, d100, d010, d110, d001, d101, d011, d111,
        )
    }

    pub fn parity_config_string(&self, sb: &mut String) {
        noise_utils::parity_noise_octave_config_string(
            sb,
            self.base.offset_x,
            self.base.offset_y,
            self.base.offset_z,
            &self.base.perms,
        );
    }
}

impl Noise for PerlinNoise {
    fn range(&self) -> Interval {
        PerlinNoise::range_const()
    }

    fn get_xy(&self, x: f64, y: f64) -> f32 {
        self.get_xyz(GradientNoise::wrap(x), 0.0, GradientNoise::wrap(y))
    }

    fn get_xyz(&self, x_in: f64, y_in: f64, z_in: f64) -> f32 {
        let x = GradientNoise::wrap(x_in) + self.base.offset_x;
        let y = GradientNoise::wrap(y_in) + self.base.offset_y;
        let z = GradientNoise::wrap(z_in) + self.base.offset_z;
        let floor_x = mth::floor_f64(x);
        let floor_y = mth::floor_f64(y);
        let floor_z = mth::floor_f64(z);
        let relative_x = (x - floor_x as f64) as f32;
        let relative_y = (y - floor_y as f64) as f32;
        let relative_z = (z - floor_z as f64) as f32;
        self.sample_and_lerp(
            floor_x, floor_y, floor_z, relative_x, relative_y, relative_z, relative_y,
        )
    }

    fn is_perlin_noise(&self) -> bool {
        true
    }
}
