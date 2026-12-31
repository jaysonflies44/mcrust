//! Port of `net/minecraft/util/Interval` — C3a, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) + bytecode-checked
//! 2026-12-30. A closed `f32` interval used for density-function and
//! noise `range()` bounds. `NaI` ("not an interval", NaN bounds) is an
//! identity-checked singleton in Java (`this == NaI`); here it is a
//! private flag set only by the `NAI` constant path, never by `of`.
//! The interned `INFINITE` / `ZERO_TO_ONE` / `NEGATIVE_ONE_TO_ONE`
//! singletons are value-equal constants (identity is unobservable
//! through the ported API). Panics carry the original
//! IllegalArgumentException / IllegalStateException messages.

use crate::java_compat::{max_f32, min_f32};
use crate::net::minecraft::util::mth;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval {
    min: f32,
    max: f32,
    nai: bool,
}

impl Interval {
    /// `Interval.NaI`
    pub const NAI: Interval = Interval {
        min: f32::NAN,
        max: f32::NAN,
        nai: true,
    };
    /// `Interval.INFINITE`
    pub const INFINITE: Interval = Interval {
        min: f32::NEG_INFINITY,
        max: f32::INFINITY,
        nai: false,
    };
    const NEGATIVE_ONE_TO_ONE: Interval = Interval {
        min: -1.0,
        max: 1.0,
        nai: false,
    };
    const ZERO_TO_ONE: Interval = Interval {
        min: 0.0,
        max: 1.0,
        nai: false,
    };

    fn new(min: f32, max: f32) -> Interval {
        Interval {
            min,
            max,
            nai: false,
        }
    }

    pub fn of(min: f32, max: f32) -> Interval {
        if max < min {
            panic!("IllegalArgumentException: max ({max}) < min ({min})");
        }
        if min.is_nan() || max.is_nan() {
            panic!(
                "IllegalArgumentException: Bounds cannot include NaN \
                 [{min}; {max}]: use Interval.NaI explicitly"
            );
        }
        if min == f32::NEG_INFINITY && max == f32::INFINITY {
            return Interval::INFINITE;
        }
        if max == 1.0 {
            if min == 0.0 {
                return Interval::ZERO_TO_ONE;
            }
            if min == -1.0 {
                return Interval::NEGATIVE_ONE_TO_ONE;
            }
        }
        Interval::new(min, max)
    }

    pub fn of_symmetric(range: f32) -> Interval {
        Interval::of(-range, range)
    }

    pub fn of_exact(value: f32) -> Interval {
        Interval::of(value, value)
    }

    /// `encapsulating(List<Interval>)`
    pub fn encapsulating(intervals: &[Interval]) -> Interval {
        if intervals.is_empty() {
            panic!("IllegalArgumentException: At least one interval required");
        }
        let mut min = f32::INFINITY;
        let mut max = f32::NEG_INFINITY;
        for interval in intervals {
            if !interval.is_nai() {
                min = min_f32(min, interval.min);
                max = max_f32(max, interval.max);
            }
        }
        if max < min {
            Interval::NAI
        } else {
            Interval::of(min, max)
        }
    }

    /// `encapsulating(float, float)`
    pub fn encapsulating_floats(first: f32, second: f32) -> Interval {
        if first.is_nan() && second.is_nan() {
            Interval::NAI
        } else if first.is_nan() {
            Interval::of_exact(second)
        } else if second.is_nan() {
            Interval::of_exact(first)
        } else {
            Interval::of(min_f32(first, second), max_f32(first, second))
        }
    }

    /// private `encapsulating(Interval, float)`
    fn encapsulating_interval_float(first: Interval, second: f32) -> Interval {
        if second.is_nan() {
            first
        } else if first.is_nai() {
            Interval::of_exact(second)
        } else {
            Interval::of(min_f32(first.min(), second), max_f32(first.max(), second))
        }
    }

    #[allow(clippy::should_implement_trait)] // Java static Interval.add
    pub fn add(left: Interval, right: Interval) -> Interval {
        let min = left.min + right.min;
        let max = left.max + right.max;
        if !min.is_nan() && !max.is_nan() {
            Interval::of(min, max)
        } else {
            Interval::NAI
        }
    }

    #[allow(clippy::should_implement_trait)] // Java static Interval.sub
    pub fn sub(left: Interval, right: Interval) -> Interval {
        let min = left.min - right.max;
        let max = left.max - right.min;
        if !min.is_nan() && !max.is_nan() {
            Interval::of(min, max)
        } else {
            Interval::NAI
        }
    }

    #[allow(clippy::should_implement_trait)] // Java static Interval.mul
    pub fn mul(left: Interval, right: Interval) -> Interval {
        if !left.is_nai() && !right.is_nai() {
            let min_min = Interval::mul_bound(left.min, right.min);
            let min_max = Interval::mul_bound(left.min, right.max);
            let max_min = Interval::mul_bound(left.max, right.min);
            let max_max = Interval::mul_bound(left.max, right.max);
            Interval::of(
                min_f32(min_f32(min_min, min_max), min_f32(max_min, max_max)),
                max_f32(max_f32(min_min, min_max), max_f32(max_min, max_max)),
            )
        } else {
            Interval::NAI
        }
    }

    fn mul_bound(left: f32, right: f32) -> f32 {
        if left != 0.0 && right != 0.0 {
            left * right
        } else {
            0.0
        }
    }

    pub fn reciprocal(input: Interval) -> Interval {
        if !input.is_nai() && (input.min != 0.0 || input.max != 0.0) {
            if !input.contains(0.0) {
                Interval::of(1.0 / input.max, 1.0 / input.min)
            } else if input.max == 0.0 {
                Interval::of(f32::NEG_INFINITY, 1.0 / input.min)
            } else if input.min == 0.0 {
                Interval::of(1.0 / input.max, f32::INFINITY)
            } else {
                Interval::INFINITE
            }
        } else {
            Interval::NAI
        }
    }

    #[allow(clippy::should_implement_trait)] // Java static Interval.div
    pub fn div(left: Interval, right: Interval) -> Interval {
        Interval::mul(left, Interval::reciprocal(right))
    }

    pub fn min_interval(left: Interval, right: Interval) -> Interval {
        if !left.is_nai() && !right.is_nai() {
            Interval::of(min_f32(left.min, right.min), min_f32(left.max, right.max))
        } else {
            Interval::NAI
        }
    }

    pub fn max_interval(left: Interval, right: Interval) -> Interval {
        if !left.is_nai() && !right.is_nai() {
            Interval::of(max_f32(left.min, right.min), max_f32(left.max, right.max))
        } else {
            Interval::NAI
        }
    }

    pub fn clamp(input: Interval, min: f32, max: f32) -> Interval {
        if min > max {
            panic!("IllegalArgumentException: min ({min}) > max ({max})");
        } else if input.is_nai() {
            Interval::NAI
        } else if input.min >= max {
            Interval::of(max, max)
        } else if input.max <= min {
            Interval::of(min, min)
        } else {
            Interval::of(max_f32(input.min, min), min_f32(input.max, max))
        }
    }

    pub fn abs(input: Interval) -> Interval {
        if input.is_nai() {
            return Interval::NAI;
        }
        let max = max_f32(input.min.abs(), input.max.abs());
        if input.contains(0.0) {
            Interval::of(0.0, max)
        } else {
            Interval::of(min_f32(input.min.abs(), input.max.abs()), max)
        }
    }

    pub fn square(input: Interval) -> Interval {
        if input.is_nai() {
            return Interval::NAI;
        }
        let max = max_f32(mth::square_f32(input.min), mth::square_f32(input.max));
        if input.contains(0.0) {
            Interval::of(0.0, max)
        } else {
            Interval::of(
                min_f32(mth::square_f32(input.min), mth::square_f32(input.max)),
                max,
            )
        }
    }

    pub fn pow(base: Interval, exponent: Interval) -> Interval {
        if !base.is_nai() && !exponent.is_nai() {
            if base.min() == base.max() {
                return Interval::pow_float(base.min(), exponent);
            }
            let mut result = Interval::encapsulating(&[
                Interval::pow_float(base.min(), exponent),
                Interval::pow_float(base.max(), exponent),
            ]);
            if base.contains(0.0) {
                if base.max() > 0.0 {
                    result = Interval::encapsulating(&[result, Interval::pow_float(0.0, exponent)]);
                }
                if base.min() < 0.0 {
                    result =
                        Interval::encapsulating(&[result, Interval::pow_float(-0.0, exponent)]);
                }
            }
            result
        } else {
            Interval::NAI
        }
    }

    fn pow_float(base: f32, exponent: Interval) -> Interval {
        if !base.is_nan() && !exponent.is_nai() {
            if exponent.min() == exponent.max() {
                let value = (base as f64).powf(exponent.min() as f64) as f32;
                if value.is_nan() {
                    Interval::NAI
                } else {
                    Interval::of_exact(value)
                }
            } else if base == 0.0 {
                Interval::mul(
                    Interval::pow_zero_base(exponent),
                    Interval::of_exact(1.0f32.copysign(base)),
                )
            } else if base == 1.0 {
                Interval::of_exact(1.0)
            } else if base > 0.0 {
                Interval::pow_positive_base(base, exponent)
            } else {
                Interval::pow_negative_base(base, exponent)
            }
        } else {
            Interval::NAI
        }
    }

    fn pow_positive_base(base: f32, exponent: Interval) -> Interval {
        if exponent.min().is_finite() && exponent.max().is_finite() {
            Interval::encapsulating_floats(
                (base as f64).powf(exponent.min() as f64) as f32,
                (base as f64).powf(exponent.max() as f64) as f32,
            )
        } else {
            Interval::pow_infinite_exponent(base, exponent)
        }
    }

    fn pow_zero_base(exponent: Interval) -> Interval {
        if exponent.contains(0.0) {
            if exponent.max() == 0.0 {
                Interval::of(1.0, f32::INFINITY)
            } else if exponent.min() == 0.0 {
                Interval::ZERO_TO_ONE
            } else {
                Interval::of(0.0, f32::INFINITY)
            }
        } else if exponent.max() < 0.0 {
            Interval::of_exact(f32::INFINITY)
        } else {
            Interval::of_exact(0.0)
        }
    }

    fn pow_infinite_exponent(base: f32, exponent: Interval) -> Interval {
        if exponent.min().is_infinite() && exponent.max().is_infinite() {
            Interval::of(0.0, f32::INFINITY)
        } else if exponent.min().is_infinite() {
            if base < 1.0 {
                Interval::of(
                    (base as f64).powf(exponent.max() as f64) as f32,
                    f32::INFINITY,
                )
            } else {
                Interval::of(0.0, (base as f64).powf(exponent.max() as f64) as f32)
            }
        } else if base < 1.0 {
            Interval::of(0.0, (base as f64).powf(exponent.min() as f64) as f32)
        } else {
            Interval::of(
                (base as f64).powf(exponent.min() as f64) as f32,
                f32::INFINITY,
            )
        }
    }

    fn pow_negative_base(base: f32, exponent: Interval) -> Interval {
        let exponent_min_int = exponent.min().ceil();
        let exponent_max_int = exponent.max().floor();
        if exponent_max_int < exponent_min_int {
            return Interval::NAI;
        }
        let base_to_min_int = (base as f64).powf(exponent_min_int as f64) as f32;
        let base_to_max_int = (base as f64).powf(exponent_max_int as f64) as f32;
        let mut result = Interval::encapsulating_floats(base_to_min_int, base_to_max_int);
        if exponent_min_int.is_infinite() {
            result = Interval::encapsulating_interval_float(result, -base_to_min_int);
        } else if exponent_min_int + 1.0 < exponent_max_int {
            result = Interval::encapsulating_interval_float(
                result,
                (base as f64).powf((exponent_min_int + 1.0) as f64) as f32,
            );
        }
        if exponent_max_int.is_infinite() {
            result = Interval::encapsulating_interval_float(result, -base_to_max_int);
        } else if exponent_max_int - 1.0 > exponent_min_int {
            result = Interval::encapsulating_interval_float(
                result,
                (base as f64).powf((exponent_max_int - 1.0) as f64) as f32,
            );
        }
        result
    }

    pub fn log(input: Interval) -> Interval {
        if input.max() < 0.0 {
            return Interval::NAI;
        }
        let clipped = Interval::max_interval(input, Interval::of_exact(0.0));
        Interval::map_monotonic(clipped, |x| (x as f64).ln() as f32)
    }

    pub fn map_monotonic(input: Interval, monotonic_op: impl Fn(f32) -> f32) -> Interval {
        if input.is_nai() {
            return Interval::NAI;
        }
        let mapped_min = monotonic_op(input.min);
        let mapped_max = monotonic_op(input.max);
        if !mapped_min.is_nan() && !mapped_max.is_nan() {
            Interval::of(
                min_f32(mapped_min, mapped_max),
                max_f32(mapped_min, mapped_max),
            )
        } else {
            panic!("IllegalStateException: Monotonic operator should not produce NaN");
        }
    }

    /// `lerp(Interval, Interval, Interval)`
    pub fn lerp(alpha: Interval, first: Interval, second: Interval) -> Interval {
        if !alpha.is_nai() && !first.is_nai() && !second.is_nai() {
            Interval::encapsulating(&[
                Interval::lerp_floats(alpha, first.min, second.min),
                Interval::lerp_floats(alpha, first.max, second.min),
                Interval::lerp_floats(alpha, first.min, second.max),
                Interval::lerp_floats(alpha, first.max, second.max),
            ])
        } else {
            Interval::NAI
        }
    }

    /// `lerp(Interval, float, float)`
    pub fn lerp_floats(alpha: Interval, first: f32, second: f32) -> Interval {
        if alpha.is_nai() || first.is_nan() || second.is_nan() {
            Interval::NAI
        } else if first.is_finite() && second.is_finite() {
            Interval::lerp_finite_bounds(alpha, first, second)
        } else {
            Interval::lerp_infinite_bounds(alpha, first, second)
        }
    }

    fn lerp_finite_bounds(alpha: Interval, first: f32, second: f32) -> Interval {
        Interval::encapsulating_floats(
            Interval::lerp_finite_bound(alpha.min, first, second),
            Interval::lerp_finite_bound(alpha.max, first, second),
        )
    }

    fn lerp_finite_bound(alpha: f32, first: f32, second: f32) -> f32 {
        first + Interval::mul_bound(alpha, second - first)
    }

    fn lerp_infinite_bounds(alpha: Interval, first: f32, second: f32) -> Interval {
        if first == second {
            return Interval::of_exact(first);
        }
        let new_min = Interval::lerp_infinite_bound(alpha.min, first, second);
        let new_max = Interval::lerp_infinite_bound(alpha.max, first, second);
        if !new_min.is_nan() && !new_max.is_nan() {
            Interval::encapsulating_floats(new_min, new_max)
        } else {
            Interval::NAI
        }
    }

    fn lerp_infinite_bound(alpha: f32, first: f32, second: f32) -> f32 {
        let first_part = Interval::mul_bound(1.0 - alpha, first);
        let second_part = Interval::mul_bound(alpha, second);
        if !first_part.is_infinite() || !second_part.is_infinite() {
            first_part + second_part
        } else if alpha <= 0.0 {
            if second > first {
                f32::NEG_INFINITY
            } else {
                f32::INFINITY
            }
        } else if alpha >= 1.0 {
            if second > first {
                f32::INFINITY
            } else {
                f32::NEG_INFINITY
            }
        } else {
            f32::NAN
        }
    }

    pub fn sign(input: Interval) -> Interval {
        if input.is_nai() {
            return Interval::NAI;
        }
        if input.min() == input.max() {
            return Interval::of_exact(signum(input.min()));
        }
        if input.contains(0.0) {
            if input.min() == 0.0 {
                Interval::of(0.0, 1.0)
            } else if input.max() == 0.0 {
                Interval::of(-1.0, 0.0)
            } else {
                Interval::of(-1.0, 1.0)
            }
        } else {
            Interval::of_exact(if input.min() > 0.0 { 1.0 } else { -1.0 })
        }
    }

    pub fn contains(&self, value: f32) -> bool {
        value >= self.min && value <= self.max
    }

    pub fn intersects(&self, other: Interval) -> bool {
        self.min <= other.max && self.max >= other.min
    }

    pub fn is_nai(&self) -> bool {
        self.nai
    }

    pub fn min(&self) -> f32 {
        self.min
    }

    pub fn max(&self) -> f32 {
        self.max
    }
}

impl std::fmt::Display for Interval {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_nai() {
            write!(f, "[NaN]")
        } else {
            write!(f, "[{}; {}]", self.min, self.max)
        }
    }
}

/// Java `Math.signum(float)`: NaN stays NaN, ±0 stays ±0.
pub fn signum(value: f32) -> f32 {
    if value > 0.0 {
        1.0
    } else if value < 0.0 {
        -1.0
    } else {
        value
    }
}
