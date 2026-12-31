//! Port of `net/minecraft/world/level/levelgen/synth/GradientNoise`
//! — C3a, TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30. Abstract base of Perlin/Simplex noise, realised as a
//! composed struct (inheritance-as-composition, as in B2).
//!
//! Construction order is exact: three `nextDouble() * noiseOffsetScale`
//! offsets, then the 256-entry permutation shuffle
//! (`nextInt(256 - i)` swaps). `wrap` honours
//! `SharedConstants.DEBUG_ENABLE_FARLANDS`, a debug-property flag
//! that is false in a normal run (traced: `debugFlag` returns false
//! unless debug properties are enabled); the farlands branch would
//! return x unchanged.

use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::level::levelgen::synth::gradient_noise__gradient::Gradient;

pub const GRADIENT: [Gradient; 16] = [
    Gradient::new(1, 1, 0),
    Gradient::new(-1, 1, 0),
    Gradient::new(1, -1, 0),
    Gradient::new(-1, -1, 0),
    Gradient::new(1, 0, 1),
    Gradient::new(-1, 0, 1),
    Gradient::new(1, 0, -1),
    Gradient::new(-1, 0, -1),
    Gradient::new(0, 1, 1),
    Gradient::new(0, -1, 1),
    Gradient::new(0, 1, -1),
    Gradient::new(0, -1, -1),
    Gradient::new(1, 1, 0),
    Gradient::new(0, -1, 1),
    Gradient::new(-1, 1, 0),
    Gradient::new(0, -1, -1),
];

/// `ROUND_OFF` (33554432); only used via the derived constants below.
pub const ROUND_OFF: i32 = 33554432;
/// `HALF_ROUND_OFF = Math.nextDown(1.6777216E7)`
pub const HALF_ROUND_OFF: f64 = f64::from_bits(16777216.0f64.to_bits() - 1);

#[derive(Debug, Clone)]
pub struct GradientNoise {
    pub perms: [i8; 256],
    pub offset_x: f64,
    pub offset_y: f64,
    pub offset_z: f64,
}

impl GradientNoise {
    /// `GradientNoise(RandomSource)` — offset scale 256.0.
    pub fn new(random: &mut dyn RandomSource) -> GradientNoise {
        GradientNoise::with_offset_scale(random, 256.0)
    }

    /// `GradientNoise(RandomSource, double noiseOffsetScale)`
    pub fn with_offset_scale(
        random: &mut dyn RandomSource,
        noise_offset_scale: f64,
    ) -> GradientNoise {
        let offset_x = random.next_double() * noise_offset_scale;
        let offset_y = random.next_double() * noise_offset_scale;
        let offset_z = random.next_double() * noise_offset_scale;
        let mut perms = [0i8; 256];
        for (i, perm) in perms.iter_mut().enumerate() {
            *perm = i as i8;
        }
        for i in 0..256 {
            let offset = random.next_int_bound(256 - i as i32) as usize;
            perms.swap(i, offset + i);
        }
        GradientNoise {
            perms,
            offset_x,
            offset_y,
            offset_z,
        }
    }

    pub fn permute(&self, x: i32) -> i32 {
        (self.perms[(x & 0xFF) as usize] as u8) as i32
    }

    pub fn permute_to_grad(&self, x: i32) -> Gradient {
        GRADIENT[(self.permute(x) & 15) as usize]
    }

    pub fn grad_dot(hash: i32, x: f32, y: f32, z: f32) -> f32 {
        GRADIENT[(hash & 15) as usize].dot(x, y, z)
    }

    pub fn wrap(x: f64) -> f64 {
        // SharedConstants.DEBUG_ENABLE_FARLANDS is false in the JAR.
        if (-HALF_ROUND_OFF..HALF_ROUND_OFF).contains(&x) {
            x
        } else {
            x - (x / 3.3554432E7 + 0.5).floor() * 3.3554432E7
        }
    }
}
