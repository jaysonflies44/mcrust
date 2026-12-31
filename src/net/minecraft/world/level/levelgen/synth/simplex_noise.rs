//! Port of `net/minecraft/world/level/levelgen/synth/SimplexNoise` —
//! C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30.

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::synth::gradient_noise::{
    GradientNoise, GRADIENT,
};
use crate::net::minecraft::world::level::levelgen::synth::noise::Noise;

#[derive(Debug, Clone)]
pub struct SimplexNoise {
    pub base: GradientNoise,
}

impl SimplexNoise {
    pub fn range_const() -> Interval {
        Interval::of_symmetric(2.0)
    }
    pub const STANDARD_DEVIATION: f64 = 0.42544;
    const SQRT_3: f64 = 1.7320508075688772; // Math.sqrt(3.0)
    const F2: f64 = 0.5 * (SimplexNoise::SQRT_3 - 1.0);
    const G2: f64 = (3.0 - SimplexNoise::SQRT_3) / 6.0;

    pub fn new(random: &mut dyn RandomSource) -> SimplexNoise {
        SimplexNoise {
            base: GradientNoise::new(random),
        }
    }

    pub fn with_discard_noise_offset(
        random: &mut dyn RandomSource,
        discard_noise_offset: bool,
    ) -> SimplexNoise {
        SimplexNoise {
            base: GradientNoise::with_offset_scale(
                random,
                if discard_noise_offset { 0.0 } else { 256.0 },
            ),
        }
    }

    fn get_corner_noise_3d(&self, index: i32, x: f64, y: f64, z: f64, base: f64) -> f64 {
        let mut t0 = base - x * x - y * y - z * z;
        if t0 < 0.0 {
            0.0
        } else {
            t0 *= t0;
            t0 * t0 * GRADIENT[index as usize].dot_f64(x, y, z)
        }
    }
}

impl Noise for SimplexNoise {
    fn range(&self) -> Interval {
        SimplexNoise::range_const()
    }

    fn get_xy(&self, x_in: f64, y_in: f64) -> f32 {
        let xin = x_in + self.base.offset_x;
        let yin = y_in + self.base.offset_y;
        let s = (xin + yin) * SimplexNoise::F2;
        let i = mth::floor_f64(xin + s);
        let j = mth::floor_f64(yin + s);
        let t = (i + j) as f64 * SimplexNoise::G2;
        let x0 = xin - (i as f64 - t);
        let y0 = yin - (j as f64 - t);
        let (i1, j1) = if x0 > y0 { (1, 0) } else { (0, 1) };
        let x1 = x0 - i1 as f64 + SimplexNoise::G2;
        let y1 = y0 - j1 as f64 + SimplexNoise::G2;
        let x2 = x0 - 1.0 + 2.0 * SimplexNoise::G2;
        let y2 = y0 - 1.0 + 2.0 * SimplexNoise::G2;
        let ii = i & 0xFF;
        let jj = j & 0xFF;
        let gi0 = self.base.permute(ii + self.base.permute(jj)) % 12;
        let gi1 = self.base.permute(ii + i1 + self.base.permute(jj + j1)) % 12;
        let gi2 = self.base.permute(ii + 1 + self.base.permute(jj + 1)) % 12;
        let n0 = self.get_corner_noise_3d(gi0, x0, y0, 0.0, 0.5);
        let n1 = self.get_corner_noise_3d(gi1, x1, y1, 0.0, 0.5);
        let n2 = self.get_corner_noise_3d(gi2, x2, y2, 0.0, 0.5);
        (70.0 * (n0 + n1 + n2)) as f32
    }

    fn get_xyz(&self, x_in: f64, y_in: f64, z_in: f64) -> f32 {
        let xin = x_in + self.base.offset_x;
        let yin = y_in + self.base.offset_y;
        let zin = z_in + self.base.offset_z;
        let s = (xin + yin + zin) * 0.3333333333333333;
        let i = mth::floor_f64(xin + s);
        let j = mth::floor_f64(yin + s);
        let k = mth::floor_f64(zin + s);
        let t = (i + j + k) as f64 * 0.16666666666666666;
        let x0 = xin - (i as f64 - t);
        let y0 = yin - (j as f64 - t);
        let z0 = zin - (k as f64 - t);
        let (i1, j1, k1, i2, j2, k2);
        if x0 >= y0 {
            if y0 >= z0 {
                i1 = 1;
                j1 = 0;
                k1 = 0;
                i2 = 1;
                j2 = 1;
                k2 = 0;
            } else if x0 >= z0 {
                i1 = 1;
                j1 = 0;
                k1 = 0;
                i2 = 1;
                j2 = 0;
                k2 = 1;
            } else {
                i1 = 0;
                j1 = 0;
                k1 = 1;
                i2 = 1;
                j2 = 0;
                k2 = 1;
            }
        } else if y0 < z0 {
            i1 = 0;
            j1 = 0;
            k1 = 1;
            i2 = 0;
            j2 = 1;
            k2 = 1;
        } else if x0 < z0 {
            i1 = 0;
            j1 = 1;
            k1 = 0;
            i2 = 0;
            j2 = 1;
            k2 = 1;
        } else {
            i1 = 0;
            j1 = 1;
            k1 = 0;
            i2 = 1;
            j2 = 1;
            k2 = 0;
        }
        let x1 = x0 - i1 as f64 + 0.16666666666666666;
        let y1 = y0 - j1 as f64 + 0.16666666666666666;
        let z1 = z0 - k1 as f64 + 0.16666666666666666;
        let x2 = x0 - i2 as f64 + 0.3333333333333333;
        let y2 = y0 - j2 as f64 + 0.3333333333333333;
        let z2 = z0 - k2 as f64 + 0.3333333333333333;
        let x3 = x0 - 1.0 + 0.5;
        let y3 = y0 - 1.0 + 0.5;
        let z3 = z0 - 1.0 + 0.5;
        let ii = i & 0xFF;
        let jj = j & 0xFF;
        let kk = k & 0xFF;
        let gi0 = self
            .base
            .permute(ii + self.base.permute(jj + self.base.permute(kk)))
            % 12;
        let gi1 = self
            .base
            .permute(ii + i1 + self.base.permute(jj + j1 + self.base.permute(kk + k1)))
            % 12;
        let gi2 = self
            .base
            .permute(ii + i2 + self.base.permute(jj + j2 + self.base.permute(kk + k2)))
            % 12;
        let gi3 = self
            .base
            .permute(ii + 1 + self.base.permute(jj + 1 + self.base.permute(kk + 1)))
            % 12;
        let n0 = self.get_corner_noise_3d(gi0, x0, y0, z0, 0.6);
        let n1 = self.get_corner_noise_3d(gi1, x1, y1, z1, 0.6);
        let n2 = self.get_corner_noise_3d(gi2, x2, y2, z2, 0.6);
        let n3 = self.get_corner_noise_3d(gi3, x3, y3, z3, 0.6);
        (32.0 * (n0 + n1 + n2 + n3)) as f32
    }
}
