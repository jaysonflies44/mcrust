//! Port of `net/minecraft/util/Mth` — B2, TESTED_PARTIAL (not parity).
//!
//! Decompiled individually with Vineflower 1.12.0 (799 lines) and
//! bytecode-checked (tools/classfile.py member counts; javap constants,
//! e.g. `equal(double,double)` compares against `1.0E-5F` widened to
//! double, `getSeed` promotion order) 2026-12-30. Static-only class →
//! module functions/constants. The public no-arg constructor has no Rust
//! counterpart.
//!
//! Overload naming: type suffixes — `floor(float)` → `floor_f32`,
//! `floor(double)` → `floor_f64`, `wrapDegrees(long)` →
//! `wrap_degrees_i64` (returns f32, as Java), `lerp` → `lerp_f32` /
//! `lerp_f64`, `square` → `square_f32/f64/i32/i64`, `getSeed(int,int,int)`
//! → `get_seed_xyz`, `outFromOrigin` 3-arg → `out_from_origin`,
//! 4-arg → `out_from_origin_step`. Unambiguous names keep plain
//! snake_case (`sin`, `cos`, `atan2`, …).
//!
//! Ported: all dependency-free members (see port-ledger.json member
//! accounting). Deferred with reasons there: `X_AXIS/Y_AXIS/Z_AXIS` and
//! `rotationAroundAxis` (JOML), `getSeed(Vec3i)`, `lerp(double,Vec3,Vec3)`,
//! `rayIntersectsAABB` (Vec3/AABB not ported), `getInt` (commons-lang
//! NumberUtils), `invSqrt(float/double)` (delegates to org.joml.Math),
//! `mulAndTruncate` (commons-lang Fraction).
//! Adapted return types: `createInsecureUUID` returns `(most, least)`
//! i64 pair (java.util.UUID not ported); `outFromOrigin` collects the
//! IntStream into a `Vec<i32>` (same sequence, eager).
//! `hsvToArgb` inlines `ARGB.color(alpha,r,g,b)` packing, verified by
//! decompiling `net/minecraft/util/ARGB` as a dependency (ARGB itself is
//! not ported in B2).
//!
//! Tables: `SIN` (65536 f32) and `ASIN_TAB`/`COS_TAB` (257 f64) are built
//! lazily with the same formulas as `<clinit>`/the SIN lambda; Rust libm
//! `sin/asin/cos` may differ from Java `Math.*` by <1 ulp, so individual
//! table entries can differ in the last bit (KNOWN_DIFFERENCES.md).

use crate::java_compat;
use crate::net::minecraft::util::random_source::{self, RandomSource};
use std::sync::OnceLock;

// Private UUID masks (fields UUID_VERSION etc. inlined as in bytecode
// use sites; values from decompiled class).
const UUID_VERSION: i64 = 61440;
const UUID_VERSION_TYPE_4: i64 = 16384;
const UUID_VARIANT: i64 = -4611686018427387904;
const UUID_VARIANT_2: i64 = i64::MIN;

/// `public static final float PI = (float) Math.PI`
pub const PI: f32 = std::f32::consts::PI;
/// `public static final float HALF_PI = (float) (Math.PI / 2)`
pub const HALF_PI: f32 = (std::f64::consts::PI / 2.0) as f32;
/// `public static final float TWO_PI = (float) (Math.PI * 2)`
pub const TWO_PI: f32 = (std::f64::consts::PI * 2.0) as f32;
/// `public static final float DEG_TO_RAD = (float) (Math.PI / 180.0)`
pub const DEG_TO_RAD: f32 = (std::f64::consts::PI / 180.0) as f32;
/// `public static final float RAD_TO_DEG = 180.0F / (float) Math.PI`
pub const RAD_TO_DEG: f32 = 180.0 / PI;
/// `public static final float EPSILON = 1.0E-5F`
pub const EPSILON: f32 = 1.0e-5;
/// `public static final float SQRT_OF_TWO = sqrt(2.0F)`
#[allow(clippy::approx_constant)] // exact Java value (float)Math.sqrt(2.0)
pub const SQRT_OF_TWO: f32 = 1.4142135;

const SIN_QUANTIZATION: usize = 65536;
const SIN_MASK: i64 = 65535;
const QUADRANT_OFFSET: usize = 16384;
const COS_OFFSET: f64 = 16384.0;
const SIN_SCALE: f64 = 10430.378350470453;
const MULTIPLY_DE_BRUIJN_BIT_POSITION: [i32; 32] = [
    0, 1, 28, 2, 29, 14, 24, 3, 30, 22, 20, 15, 25, 17, 4, 8, 31, 27, 13, 23, 21, 19, 16, 7, 26,
    12, 18, 6, 11, 5, 10, 9,
];
const ONE_SIXTH: f64 = 0.16666666666666666;
const FRAC_BIAS: f64 = f64::from_bits(4805340802404319232);

fn sin_table() -> &'static [f32; SIN_QUANTIZATION] {
    static SIN: OnceLock<Box<[f32; SIN_QUANTIZATION]>> = OnceLock::new();
    SIN.get_or_init(|| {
        let mut table = Box::new([0.0f32; SIN_QUANTIZATION]);
        for (i, entry) in table.iter_mut().enumerate() {
            *entry = (i as f64 / SIN_SCALE).sin() as f32;
        }
        table[0] = 0.0;
        table[QUADRANT_OFFSET] = 1.0;
        table[32768] = 0.0;
        table[49152] = -1.0;
        table
    })
}

fn asin_cos_tables() -> &'static ([f64; 257], [f64; 257]) {
    static TABLES: OnceLock<([f64; 257], [f64; 257])> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut asin_tab = [0.0f64; 257];
        let mut cos_tab = [0.0f64; 257];
        for ind in 0..257 {
            let v = ind as f64 / 256.0;
            let asinv = v.asin();
            cos_tab[ind] = asinv.cos();
            asin_tab[ind] = asinv;
        }
        (asin_tab, cos_tab)
    })
}

/// `public static float sin(double i)` — table lookup, not libm sin.
/// NaN input takes the negative branch and returns -0.0, as Java.
pub fn sin(i: f64) -> f32 {
    let table = sin_table();
    if i >= 0.0 {
        table[(java_compat::f64_to_i64(i * SIN_SCALE + 0.5) & SIN_MASK) as usize]
    } else {
        -table[(java_compat::f64_to_i64(-i * SIN_SCALE + 0.5) & SIN_MASK) as usize]
    }
}

/// `public static float cos(double i)` — table lookup with quadrant offset.
pub fn cos(i: f64) -> f32 {
    let table = sin_table();
    if i >= 0.0 {
        table[(java_compat::f64_to_i64(i * SIN_SCALE + COS_OFFSET + 0.5) & SIN_MASK) as usize]
    } else {
        table[(java_compat::f64_to_i64(-i * SIN_SCALE + COS_OFFSET + 0.5) & SIN_MASK) as usize]
    }
}

/// `public static float sqrt(float x)`: `(float) Math.sqrt(x)`.
pub fn sqrt(x: f32) -> f32 {
    (x as f64).sqrt() as f32
}

/// `floor(float)`: `(int) Math.floor(v)` (NaN → 0, saturates).
/// `Math.round(float)` as used via Mth call sites.
pub fn round_f32(v: f32) -> i32 {
    (v + 0.5).floor() as i32
}

pub fn floor_f32(v: f32) -> i32 {
    java_compat::f64_to_i32((v as f64).floor())
}

/// `floor(double)`: `(int) Math.floor(v)`.
pub fn floor_f64(v: f64) -> i32 {
    java_compat::f64_to_i32(v.floor())
}

/// `lfloor(double)`: `(long) Math.floor(v)`.
pub fn lfloor(v: f64) -> i64 {
    java_compat::f64_to_i64(v.floor())
}

/// `abs(float)`: `Math.abs(v)`.
pub fn abs_f32(v: f32) -> f32 {
    v.abs()
}

/// `abs(int)`: `Math.abs(v)` (`abs(i32::MIN) == i32::MIN`).
pub fn abs_i32(v: i32) -> i32 {
    java_compat::abs_i32(v)
}

/// `ceil(float)`: `(int) Math.ceil(v)`.
pub fn ceil_f32(v: f32) -> i32 {
    java_compat::f64_to_i32((v as f64).ceil())
}

/// `ceil(double)`: `(int) Math.ceil(v)`.
pub fn ceil_f64(v: f64) -> i32 {
    java_compat::f64_to_i32(v.ceil())
}

/// `ceilLong(double)`: `(long) Math.ceil(v)`.
pub fn ceil_long(v: f64) -> i64 {
    java_compat::f64_to_i64(v.ceil())
}

/// `clampedLerp(double, double, double)` — NaN factor falls through to lerp.
pub fn clamped_lerp_f64(factor: f64, min: f64, max: f64) -> f64 {
    if factor < 0.0 {
        min
    } else if factor > 1.0 {
        max
    } else {
        lerp_f64(factor, min, max)
    }
}

/// `clampedLerp(float, float, float)`.
pub fn clamped_lerp_f32(factor: f32, min: f32, max: f32) -> f32 {
    if factor < 0.0 {
        min
    } else if factor > 1.0 {
        max
    } else {
        lerp_f32(factor, min, max)
    }
}

/// `absMax(int, int)`: `Math.max(Math.abs(a), Math.abs(b))`.
pub fn abs_max_i32(a: i32, b: i32) -> i32 {
    java_compat::abs_i32(a).max(java_compat::abs_i32(b))
}

/// `absMax(float, float)` — Math.max NaN propagation preserved.
pub fn abs_max_f32(a: f32, b: f32) -> f32 {
    java_compat::max_f32(a.abs(), b.abs())
}

/// `absMax(double, double)`.
pub fn abs_max_f64(a: f64, b: f64) -> f64 {
    java_compat::max_f64(a.abs(), b.abs())
}

/// `chessboardDistance(x0, z0, x1, z1)` with wrapping subtraction.
pub fn chessboard_distance(x0: i32, z0: i32, x1: i32, z1: i32) -> i32 {
    abs_max_i32(x1.wrapping_sub(x0), z1.wrapping_sub(z0))
}

/// `floorDiv(int, int)`: `Math.floorDiv` (panics on divisor 0).
pub fn floor_div(a: i32, b: i32) -> i32 {
    java_compat::floor_div_i32(a, b)
}

/// `nextInt(RandomSource, minInclusive, maxInclusive)`.
pub fn next_int(random: &mut dyn RandomSource, min_inclusive: i32, max_inclusive: i32) -> i32 {
    if min_inclusive >= max_inclusive {
        min_inclusive
    } else {
        random
            .next_int_bound(max_inclusive.wrapping_sub(min_inclusive).wrapping_add(1))
            .wrapping_add(min_inclusive)
    }
}

/// `nextFloat(RandomSource, min, max)`.
pub fn next_float(random: &mut dyn RandomSource, min: f32, max: f32) -> f32 {
    if min >= max {
        min
    } else {
        random.next_float() * (max - min) + min
    }
}

/// `nextDouble(RandomSource, min, max)`.
pub fn next_double(random: &mut dyn RandomSource, min: f64, max: f64) -> f64 {
    if min >= max {
        min
    } else {
        random.next_double() * (max - min) + min
    }
}

/// `equal(float, float)`: `Math.abs(b - a) < 1.0E-5F`.
pub fn equal_f32(a: f32, b: f32) -> bool {
    (b - a).abs() < EPSILON
}

/// `equal(double, double)`: threshold is `1.0E-5F` widened to double
/// (bytecode-verified), not the double literal 1.0E-5.
pub fn equal_f64(a: f64, b: f64) -> bool {
    (b - a).abs() < EPSILON as f64
}

/// `positiveModulo(int, int)`: `Math.floorMod`.
pub fn positive_modulo_i32(input: i32, modulo: i32) -> i32 {
    java_compat::floor_mod_i32(input, modulo)
}

/// `positiveModulo(float, float)`: `(input % mod + mod) % mod`.
pub fn positive_modulo_f32(input: f32, modulo: f32) -> f32 {
    (input % modulo + modulo) % modulo
}

/// `positiveModulo(double, double)`.
pub fn positive_modulo_f64(input: f64, modulo: f64) -> f64 {
    (input % modulo + modulo) % modulo
}

/// `isMultipleOf(dividend, divisor)`: `dividend % divisor == 0`.
pub fn is_multiple_of(dividend: i32, divisor: i32) -> bool {
    java_compat::rem_i32(dividend, divisor) == 0
}

/// `packDegrees(float)`: `(byte) floor(angle * 256.0F / 360.0F)`.
pub fn pack_degrees(angle: f32) -> i8 {
    java_compat::narrow_i32_to_i8(floor_f32(angle * 256.0 / 360.0))
}

/// `unpackDegrees(byte)`: `rot * 360 / 256.0F` (int product, float divide).
pub fn unpack_degrees(rot: i8) -> f32 {
    (rot as i32).wrapping_mul(360) as f32 / 256.0
}

/// `wrapDegrees(int)` → [-180, 180).
pub fn wrap_degrees_i32(angle: i32) -> i32 {
    let mut normalized = java_compat::rem_i32(angle, 360);
    if normalized >= 180 {
        normalized -= 360;
    }
    if normalized < -180 {
        normalized += 360;
    }
    normalized
}

/// `wrapDegrees(long)` → float in [-180, 180).
pub fn wrap_degrees_i64(angle: i64) -> f32 {
    let mut normalized = java_compat::rem_i64(angle, 360) as f32;
    if normalized >= 180.0 {
        normalized -= 360.0;
    }
    if normalized < -180.0 {
        normalized += 360.0;
    }
    normalized
}

/// `wrapDegrees(float)`.
pub fn wrap_degrees_f32(angle: f32) -> f32 {
    let mut normalized = angle % 360.0;
    if normalized >= 180.0 {
        normalized -= 360.0;
    }
    if normalized < -180.0 {
        normalized += 360.0;
    }
    normalized
}

/// `wrapDegrees(double)`.
pub fn wrap_degrees_f64(angle: f64) -> f64 {
    let mut normalized = angle % 360.0;
    if normalized >= 180.0 {
        normalized -= 360.0;
    }
    if normalized < -180.0 {
        normalized += 360.0;
    }
    normalized
}

/// `wrapDegrees90(float)` → [-45, 45).
pub fn wrap_degrees90(angle: f32) -> f32 {
    let mut normalized = angle % 90.0;
    if normalized >= 45.0 {
        normalized -= 90.0;
    }
    if normalized < -45.0 {
        normalized += 90.0;
    }
    normalized
}

/// `degreesDifference(fromAngle, toAngle)`.
pub fn degrees_difference(from_angle: f32, to_angle: f32) -> f32 {
    wrap_degrees_f32(to_angle - from_angle)
}

/// `degreesDifferenceAbs(angleA, angleB)`.
pub fn degrees_difference_abs(angle_a: f32, angle_b: f32) -> f32 {
    abs_f32(degrees_difference(angle_a, angle_b))
}

/// `rotateIfNecessary(baseAngle, targetAngle, maxAngleDiff)` —
/// `Math.clamp` throws (panics here) if maxAngleDiff is negative/NaN.
pub fn rotate_if_necessary(base_angle: f32, target_angle: f32, max_angle_diff: f32) -> f32 {
    let delta = degrees_difference(base_angle, target_angle);
    let clamped = java_compat::clamp_f32(delta, -max_angle_diff, max_angle_diff);
    target_angle - clamped
}

/// `approach(current, target, increment)`.
pub fn approach(current: f32, target: f32, increment: f32) -> f32 {
    let increment = abs_f32(increment);
    if current < target {
        java_compat::clamp_f32(current + increment, current, target)
    } else {
        java_compat::clamp_f32(current - increment, target, current)
    }
}

/// `approachDegrees(current, target, increment)`.
pub fn approach_degrees(current: f32, target: f32, increment: f32) -> f32 {
    let difference = degrees_difference(current, target);
    approach(current, current + difference, increment)
}

/// `smallestEncompassingPowerOfTwo(int)` — wrapping bit smear, as Java.
pub fn smallest_encompassing_power_of_two(input: i32) -> i32 {
    let mut result = input.wrapping_sub(1);
    result |= result >> 1;
    result |= result >> 2;
    result |= result >> 4;
    result |= result >> 8;
    result |= result >> 16;
    result.wrapping_add(1)
}

/// `smallestSquareSide(int)`: `ceil(Math.sqrt(itemCount))`.
pub fn smallest_square_side(item_count: i32) -> i32 {
    assert!(
        item_count >= 0,
        "IllegalArgumentException: itemCount must be greater than or equal to zero"
    );
    ceil_f64((item_count as f64).sqrt())
}

/// `isPowerOfTwo(int)`.
pub fn is_power_of_two_i32(input: i32) -> bool {
    input != 0 && (input & input.wrapping_sub(1)) == 0
}

/// `isPowerOfTwo(long)`.
pub fn is_power_of_two_i64(input: i64) -> bool {
    input != 0 && (input & input.wrapping_sub(1)) == 0
}

/// `ceillog2(int)` via the de Bruijn table.
pub fn ceillog2(input: i32) -> i32 {
    let input = if is_power_of_two_i32(input) {
        input
    } else {
        smallest_encompassing_power_of_two(input)
    };
    let index = java_compat::narrow_i64_to_i32((input as i64).wrapping_mul(125613361) >> 27) & 31;
    MULTIPLY_DE_BRUIJN_BIT_POSITION[index as usize]
}

/// `log2(int)`.
pub fn log2(input: i32) -> i32 {
    ceillog2(input) - if is_power_of_two_i32(input) { 0 } else { 1 }
}

/// `frac(float)`: `num - floor(num)`.
pub fn frac_f32(num: f32) -> f32 {
    num - floor_f32(num) as f32
}

/// `frac(double)`: `num - lfloor(num)`.
pub fn frac_f64(num: f64) -> f64 {
    num - lfloor(num) as f64
}

/// `@Deprecated getSeed(int x, int y, int z)` — promotion order
/// bytecode-verified: `x * 3129871` is int math, `z * 116129781L` long.
pub fn get_seed_xyz(x: i32, y: i32, z: i32) -> i64 {
    let mut seed =
        (x.wrapping_mul(3129871) as i64) ^ (z as i64).wrapping_mul(116129781) ^ (y as i64);
    seed = seed
        .wrapping_mul(seed)
        .wrapping_mul(42317861)
        .wrapping_add(seed.wrapping_mul(11));
    seed >> 16
}

/// `createInsecureUUID(RandomSource)` → `(mostSignificantBits,
/// leastSignificantBits)` of the Java UUID (type-4 version/variant bits
/// forced exactly as the original masks).
pub fn create_insecure_uuid(random: &mut dyn RandomSource) -> (i64, i64) {
    let most = (random.next_long() & !UUID_VERSION) | UUID_VERSION_TYPE_4;
    let least = (random.next_long() & !UUID_VARIANT) | UUID_VARIANT_2;
    (most, least)
}

/// `inverseLerp(double, double, double)`.
pub fn inverse_lerp_f64(value: f64, min: f64, max: f64) -> f64 {
    (value - min) / (max - min)
}

/// `inverseLerp(float, float, float)`.
pub fn inverse_lerp_f32(value: f32, min: f32, max: f32) -> f32 {
    (value - min) / (max - min)
}

/// `atan2(double y, double x)` — the table-based approximation from the
/// original (not libm atan2). NaN in either input yields NaN via d2.
pub fn atan2(mut y: f64, mut x: f64) -> f64 {
    let d2 = x * x + y * y;
    if d2.is_nan() {
        return f64::NAN;
    }
    let neg_y = y < 0.0;
    if neg_y {
        y = -y;
    }
    let neg_x = x < 0.0;
    if neg_x {
        x = -x;
    }
    let steep = y > x;
    if steep {
        std::mem::swap(&mut x, &mut y);
    }
    let rinv = fast_inv_sqrt(d2);
    x *= rinv;
    y *= rinv;
    let yp = FRAC_BIAS + y;
    // Java: (int) Double.doubleToRawLongBits(yp) — narrowing cast.
    let index = java_compat::narrow_i64_to_i32(yp.to_bits() as i64);
    let (asin_tab, cos_tab) = asin_cos_tables();
    let phi = asin_tab[index as usize];
    let c_phi = cos_tab[index as usize];
    let s_phi = yp - FRAC_BIAS;
    let sd = y * c_phi - x * s_phi;
    let d = (6.0 + sd * sd) * sd * ONE_SIXTH;
    let mut theta = phi + d;
    if steep {
        theta = (std::f64::consts::PI / 2.0) - theta;
    }
    if neg_x {
        theta = std::f64::consts::PI - theta;
    }
    if neg_y {
        theta = -theta;
    }
    theta
}

/// `@Deprecated fastInvSqrt(double)` — bit hack, one Newton iteration.
pub fn fast_inv_sqrt(x: f64) -> f64 {
    let xhalf = 0.5 * x;
    let mut i = x.to_bits() as i64;
    i = 6910469410427058090i64.wrapping_sub(i >> 1);
    let x = f64::from_bits(i as u64);
    x * (1.5 - xhalf * x * x)
}

/// `fastInvCubeRoot(float)`. Java `Float.floatToIntBits` canonicalises
/// NaN payloads; Rust `to_bits` does not (documented difference).
pub fn fast_inv_cube_root(x: f32) -> f32 {
    let mut i = x.to_bits() as i32;
    i = 1419967116i32.wrapping_sub(java_compat::div_i32(i, 3));
    let mut y = f32::from_bits(i as u32);
    y = 0.6666667 * y + 1.0 / (3.0 * y * y * x);
    0.6666667 * y + 1.0 / (3.0 * y * y * x)
}

/// `hsvToRgb(hue, saturation, value)` = `hsvToArgb(…, 0)`.
pub fn hsv_to_rgb(hue: f32, saturation: f32, value: f32) -> i32 {
    hsv_to_argb(hue, saturation, value, 0)
}

/// `hsvToArgb(hue, saturation, value, alpha)`. Out-of-range hue sector
/// throws RuntimeException in Java (panic here; float formatting in the
/// message follows Rust, not Java `Float.toString`).
pub fn hsv_to_argb(hue: f32, saturation: f32, value: f32, alpha: i32) -> i32 {
    let h = java_compat::rem_i32(java_compat::f32_to_i32(hue * 6.0), 6);
    let f = hue * 6.0 - h as f32;
    let p = value * (1.0 - saturation);
    let q = value * (1.0 - f * saturation);
    let t = value * (1.0 - (1.0 - f) * saturation);
    let (red, green, blue) = match h {
        0 => (value, t, p),
        1 => (q, value, p),
        2 => (p, value, t),
        3 => (p, q, value),
        4 => (t, p, value),
        5 => (value, p, q),
        _ => panic!(
            "RuntimeException: Something went wrong when converting from HSV to RGB. \
             Input was {hue}, {saturation}, {value}"
        ),
    };
    // ARGB.color(alpha, r, g, b) packing, verified against ARGB decompile.
    let r = java_compat::clamp_i32(java_compat::f32_to_i32(red * 255.0), 0, 255);
    let g = java_compat::clamp_i32(java_compat::f32_to_i32(green * 255.0), 0, 255);
    let b = java_compat::clamp_i32(java_compat::f32_to_i32(blue * 255.0), 0, 255);
    ((alpha & 0xFF) << 24) | ((r & 0xFF) << 16) | ((g & 0xFF) << 8) | (b & 0xFF)
}

/// `murmurHash3Mixer(int)` — wrapping multiplies, logical shifts.
pub fn murmur_hash3_mixer(mut hash: i32) -> i32 {
    hash ^= java_compat::ushr_i32(hash, 16);
    hash = hash.wrapping_mul(-2048144789);
    hash ^= java_compat::ushr_i32(hash, 13);
    hash = hash.wrapping_mul(-1028477387);
    hash ^ java_compat::ushr_i32(hash, 16)
}

/// `binarySearch(int from, int to, IntPredicate condition)`.
pub fn binary_search<F: FnMut(i32) -> bool>(mut from: i32, to: i32, mut condition: F) -> i32 {
    let mut len = to.wrapping_sub(from);
    while len > 0 {
        let half = java_compat::div_i32(len, 2);
        let middle = from.wrapping_add(half);
        if condition(middle) {
            len = half;
        } else {
            from = middle.wrapping_add(1);
            len = len.wrapping_sub(half.wrapping_add(1));
        }
    }
    from
}

/// `lerpInt(float alpha, int p0, int p1)`.
pub fn lerp_int(alpha: f32, p0: i32, p1: i32) -> i32 {
    p0.wrapping_add(floor_f32(alpha * p1.wrapping_sub(p0) as f32))
}

/// `lerpDiscrete(float alpha, int p0, int p1)`.
pub fn lerp_discrete(alpha: f32, p0: i32, p1: i32) -> i32 {
    let delta = p1.wrapping_sub(p0);
    p0.wrapping_add(floor_f32(alpha * delta.wrapping_sub(1) as f32))
        .wrapping_add(if alpha > 0.0 { 1 } else { 0 })
}

/// `lerp(float, float, float)`.
pub fn lerp_f32(alpha: f32, p0: f32, p1: f32) -> f32 {
    p0 + alpha * (p1 - p0)
}

/// `lerp2(float ×6)`.
#[allow(clippy::too_many_arguments)]
pub fn lerp2_f32(alpha1: f32, alpha2: f32, x00: f32, x10: f32, x01: f32, x11: f32) -> f32 {
    lerp_f32(
        alpha2,
        lerp_f32(alpha1, x00, x10),
        lerp_f32(alpha1, x01, x11),
    )
}

/// `lerp3(float ×11)`.
#[allow(clippy::too_many_arguments)]
pub fn lerp3_f32(
    alpha1: f32,
    alpha2: f32,
    alpha3: f32,
    x000: f32,
    x100: f32,
    x010: f32,
    x110: f32,
    x001: f32,
    x101: f32,
    x011: f32,
    x111: f32,
) -> f32 {
    lerp_f32(
        alpha3,
        lerp2_f32(alpha1, alpha2, x000, x100, x010, x110),
        lerp2_f32(alpha1, alpha2, x001, x101, x011, x111),
    )
}

/// `lerp(double, double, double)`.
pub fn lerp_f64(alpha: f64, p0: f64, p1: f64) -> f64 {
    p0 + alpha * (p1 - p0)
}

/// `lerp2(double ×6)`.
#[allow(clippy::too_many_arguments)]
pub fn lerp2_f64(alpha1: f64, alpha2: f64, x00: f64, x10: f64, x01: f64, x11: f64) -> f64 {
    lerp_f64(
        alpha2,
        lerp_f64(alpha1, x00, x10),
        lerp_f64(alpha1, x01, x11),
    )
}

/// `lerp3(double ×11)`.
#[allow(clippy::too_many_arguments)]
pub fn lerp3_f64(
    alpha1: f64,
    alpha2: f64,
    alpha3: f64,
    x000: f64,
    x100: f64,
    x010: f64,
    x110: f64,
    x001: f64,
    x101: f64,
    x011: f64,
    x111: f64,
) -> f64 {
    lerp_f64(
        alpha3,
        lerp2_f64(alpha1, alpha2, x000, x100, x010, x110),
        lerp2_f64(alpha1, alpha2, x001, x101, x011, x111),
    )
}

/// `catmullrom(float alpha, float p0..p3)` — grouping as decompiled.
pub fn catmullrom(alpha: f32, p0: f32, p1: f32, p2: f32, p3: f32) -> f32 {
    0.5 * (2.0 * p1
        + (p2 - p0) * alpha
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * alpha * alpha
        + (3.0 * p1 - p0 - 3.0 * p2 + p3) * alpha * alpha * alpha)
}

/// `smoothstep(float x)`.
pub fn smoothstep(x: f32) -> f32 {
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

/// `smoothstepDerivative(float x)`.
pub fn smoothstep_derivative(x: f32) -> f32 {
    30.0 * x * x * (x - 1.0) * (x - 1.0)
}

/// `sign(double)` — NaN returns -1 (both comparisons false), as Java.
pub fn sign(number: f64) -> i32 {
    if number == 0.0 {
        0
    } else if number > 0.0 {
        1
    } else {
        -1
    }
}

/// `rotLerp(float a, float from, float to)`.
pub fn rot_lerp_f32(a: f32, from: f32, to: f32) -> f32 {
    from + a * wrap_degrees_f32(to - from)
}

/// `rotLerp(double a, double from, double to)`.
pub fn rot_lerp_f64(a: f64, from: f64, to: f64) -> f64 {
    from + a * wrap_degrees_f64(to - from)
}

/// `rotLerpRad(float a, float from, float to)` — while-loop wrapping
/// (infinite loop on NaN/infinite diff, exactly as Java).
pub fn rot_lerp_rad(a: f32, from: f32, to: f32) -> f32 {
    let mut diff = to - from;
    while diff < -PI {
        diff += TWO_PI;
    }
    while diff >= PI {
        diff -= TWO_PI;
    }
    from + a * diff
}

/// `triangleWave(float index, float period)`.
pub fn triangle_wave(index: f32, period: f32) -> f32 {
    ((index % period - period * 0.5).abs() - period * 0.25) / (period * 0.25)
}

/// `square(float)`.
pub fn square_f32(x: f32) -> f32 {
    x * x
}

/// `cube(float)`.
pub fn cube(x: f32) -> f32 {
    x * x * x
}

/// `square(double)`.
pub fn square_f64(x: f64) -> f64 {
    x * x
}

/// `square(int)` — wrapping.
pub fn square_i32(x: i32) -> i32 {
    x.wrapping_mul(x)
}

/// `square(long)` — wrapping.
pub fn square_i64(x: i64) -> i64 {
    x.wrapping_mul(x)
}

/// `clampedMap(double ×5)`.
pub fn clamped_map_f64(value: f64, from_min: f64, from_max: f64, to_min: f64, to_max: f64) -> f64 {
    clamped_lerp_f64(inverse_lerp_f64(value, from_min, from_max), to_min, to_max)
}

/// `clampedMap(float ×5)`.
pub fn clamped_map_f32(value: f32, from_min: f32, from_max: f32, to_min: f32, to_max: f32) -> f32 {
    clamped_lerp_f32(inverse_lerp_f32(value, from_min, from_max), to_min, to_max)
}

/// `map(double ×5)`.
pub fn map_f64(value: f64, from_min: f64, from_max: f64, to_min: f64, to_max: f64) -> f64 {
    lerp_f64(inverse_lerp_f64(value, from_min, from_max), to_min, to_max)
}

/// `map(float ×5)`.
pub fn map_f32(value: f32, from_min: f32, from_max: f32, to_min: f32, to_max: f32) -> f32 {
    lerp_f32(inverse_lerp_f32(value, from_min, from_max), to_min, to_max)
}

/// `wobble(double coord)` — seeded SingleThreadedRandomSource via
/// `RandomSource.createThreadLocalInstance(floor(coord * 3000.0))`.
pub fn wobble(coord: f64) -> f64 {
    let mut random =
        random_source::create_thread_local_instance_with_seed(floor_f64(coord * 3000.0) as i64);
    coord + (2.0 * random.next_double() - 1.0) * 1.0e-7 / 2.0
}

/// `roundToward(int, int)`.
pub fn round_toward_i32(input: i32, multiple: i32) -> i32 {
    positive_ceil_div_i32(input, multiple).wrapping_mul(multiple)
}

/// `roundToward(long, long)`.
pub fn round_toward_i64(input: i64, multiple: i64) -> i64 {
    positive_ceil_div_i64(input, multiple).wrapping_mul(multiple)
}

/// `positiveCeilDiv(int, int)`: `-Math.floorDiv(-input, divisor)`.
pub fn positive_ceil_div_i32(input: i32, divisor: i32) -> i32 {
    java_compat::floor_div_i32(input.wrapping_neg(), divisor).wrapping_neg()
}

/// `positiveCeilDiv(long, long)`.
pub fn positive_ceil_div_i64(input: i64, divisor: i64) -> i64 {
    java_compat::floor_div_i64(input.wrapping_neg(), divisor).wrapping_neg()
}

/// `randomBetweenInclusive(RandomSource, min, maxInclusive)`.
pub fn random_between_inclusive(
    random: &mut dyn RandomSource,
    min: i32,
    max_inclusive: i32,
) -> i32 {
    random
        .next_int_bound(max_inclusive.wrapping_sub(min).wrapping_add(1))
        .wrapping_add(min)
}

/// `randomBetween(RandomSource, min, maxExclusive)`.
pub fn random_between(random: &mut dyn RandomSource, min: f32, max_exclusive: f32) -> f32 {
    random.next_float() * (max_exclusive - min) + min
}

/// `normal(RandomSource, mean, deviation)`.
pub fn normal(random: &mut dyn RandomSource, mean: f32, deviation: f32) -> f32 {
    mean + random.next_gaussian() as f32 * deviation
}

/// `lengthSquared(double, double)`.
pub fn length_squared_f64_2(x: f64, y: f64) -> f64 {
    x * x + y * y
}

/// `lengthSquared(float, float)`.
pub fn length_squared_f32_2(x: f32, y: f32) -> f32 {
    x * x + y * y
}

/// `length(double, double)`: `Math.sqrt(lengthSquared(x, y))`.
pub fn length_f64_2(x: f64, y: f64) -> f64 {
    length_squared_f64_2(x, y).sqrt()
}

/// `length(float, float)`: `(float) Math.sqrt(lengthSquared(x, y))`.
pub fn length_f32_2(x: f32, y: f32) -> f32 {
    (length_squared_f32_2(x, y) as f64).sqrt() as f32
}

/// `lengthSquared(double, double, double)`.
pub fn length_squared_f64_3(x: f64, y: f64, z: f64) -> f64 {
    x * x + y * y + z * z
}

/// `length(double, double, double)`.
pub fn length_f64_3(x: f64, y: f64, z: f64) -> f64 {
    length_squared_f64_3(x, y, z).sqrt()
}

/// `length(float, float, float)`: via Mth.sqrt.
pub fn length_f32_3(x: f32, y: f32, z: f32) -> f32 {
    sqrt(length_squared_f32_3(x, y, z))
}

/// `lengthSquared(float, float, float)`.
pub fn length_squared_f32_3(x: f32, y: f32, z: f32) -> f32 {
    x * x + y * y + z * z
}

/// `quantize(double value, int quantizeResolution)`:
/// `floor(value / resolution) * resolution` (wrapping int multiply).
pub fn quantize(value: f64, quantize_resolution: i32) -> i32 {
    floor_f64(value / quantize_resolution as f64).wrapping_mul(quantize_resolution)
}

/// `outFromOrigin(origin, lowerBound, upperBound)` (step 1).
pub fn out_from_origin(origin: i32, lower_bound: i32, upper_bound: i32) -> Vec<i32> {
    out_from_origin_step(origin, lower_bound, upper_bound, 1)
}

/// `outFromOrigin(origin, lowerBound, upperBound, stepSize)` — the Java
/// IntStream.iterate sequence collected eagerly. Synthetic lambdas
/// `lambda$outFromOrigin$0/1` are the hasNext/next closures below.
pub fn out_from_origin_step(
    origin: i32,
    lower_bound: i32,
    upper_bound: i32,
    step_size: i32,
) -> Vec<i32> {
    assert!(
        lower_bound <= upper_bound,
        "IllegalArgumentException: upperBound {upper_bound} expected to be > lowerBound {lower_bound}"
    );
    assert!(
        step_size >= 1,
        "IllegalArgumentException: step size expected to be >= 1, was {step_size}"
    );
    let clamped_origin = java_compat::clamp_i32(origin, lower_bound, upper_bound);
    let has_next = |cursor: i32| {
        let current_distance = java_compat::abs_i32(clamped_origin.wrapping_sub(cursor));
        clamped_origin.wrapping_sub(current_distance) >= lower_bound
            || clamped_origin.wrapping_add(current_distance) <= upper_bound
    };
    let next = |cursor: i32| {
        let previous_was_negative = cursor <= clamped_origin;
        let current_distance = java_compat::abs_i32(clamped_origin.wrapping_sub(cursor));
        let can_move_positive = clamped_origin
            .wrapping_add(current_distance)
            .wrapping_add(step_size)
            <= upper_bound;
        if !previous_was_negative || !can_move_positive {
            let attempted_step = clamped_origin
                .wrapping_sub(current_distance)
                .wrapping_sub(if previous_was_negative { step_size } else { 0 });
            if attempted_step >= lower_bound {
                return attempted_step;
            }
        }
        clamped_origin
            .wrapping_add(current_distance)
            .wrapping_add(step_size)
    };
    let mut out = Vec::new();
    let mut cursor = clamped_origin;
    while has_next(cursor) {
        out.push(cursor);
        cursor = next(cursor);
    }
    out
}
