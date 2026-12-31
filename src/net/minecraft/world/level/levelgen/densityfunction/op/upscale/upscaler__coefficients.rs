//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/upscale/Upscaler$Coefficients`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30. `Ease.inOutSine(x) =
//! -(Mth.cos(PI * x) - 1) / 2` traced from Ease.

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscale_function__mode::Mode;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler__coefficients__cubic::Cubic;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler__coefficients__linear::Linear;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::upscale::upscaler__coefficients__nearest::Nearest;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Coefficients {
    Nearest(Nearest),
    Linear(Linear),
    Cubic(Cubic),
}

impl Coefficients {
    pub const NEAREST_NEIGHBOR: Coefficients = Coefficients::Nearest(Nearest);

    pub fn compute_table(cell_size: i32, mode: Mode) -> Vec<Coefficients> {
        (0..cell_size)
            .map(|i| Coefficients::compute(mode, i as f32 / cell_size as f32))
            .collect()
    }

    pub fn modify_range_table(input: Interval, cell_size: i32, mode: Mode) -> Interval {
        let ranges: Vec<Interval> = Coefficients::compute_table(cell_size, mode)
            .iter()
            .map(|coefficients| coefficients.modify_range(input))
            .collect();
        Interval::encapsulating(&ranges)
    }

    pub fn compute(mode: Mode, alpha: f32) -> Coefficients {
        match mode {
            Mode::NearestNeighbor => Coefficients::NEAREST_NEIGHBOR,
            Mode::InterpolateLinear => Coefficients::interpolate_linear(alpha),
            Mode::InterpolateCosine => Coefficients::interpolate_cosine(alpha),
            Mode::InterpolateCubic => Coefficients::interpolate_cubic(alpha),
            Mode::BSplineCubic => Coefficients::cubic_b_spline(alpha),
        }
    }

    pub fn interpolate_linear(alpha: f32) -> Coefficients {
        Coefficients::Linear(Linear::new(1.0 - alpha, alpha))
    }

    pub fn interpolate_cosine(alpha: f32) -> Coefficients {
        // Ease.inOutSine
        let eased = -(mth::cos((std::f32::consts::PI * alpha) as f64) - 1.0) / 2.0;
        Coefficients::interpolate_linear(eased)
    }

    pub fn interpolate_cubic(alpha: f32) -> Coefficients {
        Coefficients::Cubic(Cubic::new(
            -0.5 * mth::cube(alpha) + mth::square_f32(alpha) - 0.5 * alpha,
            1.5 * mth::cube(alpha) - 2.5 * mth::square_f32(alpha) + 1.0,
            -1.5 * mth::cube(alpha) + 2.0 * mth::square_f32(alpha) + 0.5 * alpha,
            0.5 * mth::cube(alpha) - 0.5 * mth::square_f32(alpha),
        ))
    }

    pub fn cubic_b_spline(alpha: f32) -> Coefficients {
        Coefficients::Cubic(Cubic::new(
            mth::cube(1.0 - alpha) / 6.0,
            (3.0 * mth::cube(alpha) - 6.0 * mth::square_f32(alpha) + 4.0) / 6.0,
            (-3.0 * mth::cube(alpha) + 3.0 * mth::square_f32(alpha) + 3.0 * alpha + 1.0) / 6.0,
            mth::cube(alpha) / 6.0,
        ))
    }

    pub fn multiply(&self, samples: &[f32], start_index: usize, stride: usize) -> f32 {
        match self {
            Coefficients::Nearest(nearest) => nearest.multiply(samples, start_index, stride),
            Coefficients::Linear(linear) => linear.multiply(samples, start_index, stride),
            Coefficients::Cubic(cubic) => cubic.multiply(samples, start_index, stride),
        }
    }

    pub fn as_array(&self) -> Vec<f32> {
        match self {
            Coefficients::Nearest(nearest) => nearest.as_array().to_vec(),
            Coefficients::Linear(linear) => linear.as_array().to_vec(),
            Coefficients::Cubic(cubic) => cubic.as_array().to_vec(),
        }
    }

    pub fn modify_range(&self, input: Interval) -> Interval {
        let mut sum = Interval::of_exact(0.0);
        for coefficient in self.as_array() {
            sum = Interval::add(sum, Interval::mul(Interval::of_exact(coefficient), input));
        }
        sum
    }
}
