//! Java primitive-semantics helpers (master prompt §7, Phase 2.1/2.2).
//!
//! Only helpers actually needed by ported classes live here; each is tested
//! (unit tests below + `tests/b2_java_compat.rs`). Java exceptions that have
//! no Rust counterpart yet (Phase 1.4/2.9 NOT_STARTED) surface as panics
//! carrying the original message — recorded in KNOWN_DIFFERENCES.md.
//!
//! Semantics implemented, per JLS / `java.lang.Math`:
//! - two's-complement wrapping is Rust `wrapping_*` at call sites;
//! - narrowing casts truncate low bits (`as` on integers does exactly this);
//! - float→int casts saturate and map NaN to 0 (Rust `as` matches);
//! - int division/remainder truncate toward zero, `MIN / -1 == MIN`,
//!   division by zero throws `ArithmeticException` (panic here);
//! - shift distances are masked (31 for int, 63 for long);
//! - `Math.max/min` propagate NaN and order -0.0 < +0.0 (Rust `f32::max`
//!   does neither reliably), `Math.clamp` propagates a NaN value and
//!   throws on NaN/inverted bounds;
//! - `String.hashCode` runs over UTF-16 code units;
//! - MD5 (needed by `RandomSupport.seedFromHashOf`, Guava `Hashing.md5()`).

/// Java `(int)` narrowing of a long: keep the low 32 bits.
pub fn narrow_i64_to_i32(v: i64) -> i32 {
    v as i32
}

/// Java `(byte)` narrowing of an int: keep the low 8 bits, sign-extended.
pub fn narrow_i32_to_i8(v: i32) -> i8 {
    v as i8
}

/// Java `(int)` cast of a double: NaN → 0, saturates at MIN/MAX, else
/// truncates toward zero. (Rust `as` has identical semantics; this wrapper
/// names the intent and is pinned by tests.)
pub fn f64_to_i32(v: f64) -> i32 {
    v as i32
}

/// Java `(long)` cast of a double: NaN → 0, saturates, truncates.
pub fn f64_to_i64(v: f64) -> i64 {
    v as i64
}

/// Java `(int)` cast of a float: NaN → 0, saturates, truncates.
pub fn f32_to_i32(v: f32) -> i32 {
    v as i32
}

/// Java int division: truncates toward zero, `i32::MIN / -1 == i32::MIN`
/// (wraps, no exception), division by zero throws ArithmeticException.
pub fn div_i32(a: i32, b: i32) -> i32 {
    assert!(b != 0, "ArithmeticException: / by zero");
    a.wrapping_div(b)
}

/// Java int remainder: sign follows the dividend; `i32::MIN % -1 == 0`.
pub fn rem_i32(a: i32, b: i32) -> i32 {
    assert!(b != 0, "ArithmeticException: / by zero");
    a.wrapping_rem(b)
}

/// Java long division (see [`div_i32`]).
pub fn div_i64(a: i64, b: i64) -> i64 {
    assert!(b != 0, "ArithmeticException: / by zero");
    a.wrapping_div(b)
}

/// Java long remainder (see [`rem_i32`]).
pub fn rem_i64(a: i64, b: i64) -> i64 {
    assert!(b != 0, "ArithmeticException: / by zero");
    a.wrapping_rem(b)
}

/// `Math.floorDiv(int, int)`: quotient rounded toward negative infinity;
/// `floorDiv(i32::MIN, -1) == i32::MIN` (overflow wraps, per Math docs).
pub fn floor_div_i32(a: i32, b: i32) -> i32 {
    assert!(b != 0, "ArithmeticException: / by zero");
    let q = a.wrapping_div(b);
    if (a ^ b) < 0 && q.wrapping_mul(b) != a {
        q.wrapping_sub(1)
    } else {
        q
    }
}

/// `Math.floorMod(int, int)`: result has the sign of the divisor (or zero).
pub fn floor_mod_i32(a: i32, b: i32) -> i32 {
    assert!(b != 0, "ArithmeticException: / by zero");
    let r = a.wrapping_rem(b);
    if r != 0 && (a ^ b) < 0 {
        r.wrapping_add(b)
    } else {
        r
    }
}

/// `Math.floorDiv(long, long)`.
pub fn floor_div_i64(a: i64, b: i64) -> i64 {
    assert!(b != 0, "ArithmeticException: / by zero");
    let q = a.wrapping_div(b);
    if (a ^ b) < 0 && q.wrapping_mul(b) != a {
        q.wrapping_sub(1)
    } else {
        q
    }
}

/// `Math.floorMod(long, long)`.
pub fn floor_mod_i64(a: i64, b: i64) -> i64 {
    assert!(b != 0, "ArithmeticException: / by zero");
    let r = a.wrapping_rem(b);
    if r != 0 && (a ^ b) < 0 {
        r.wrapping_add(b)
    } else {
        r
    }
}

/// Java `>>` on long: arithmetic shift, distance masked to 6 bits.
pub fn shr_i64(v: i64, distance: i32) -> i64 {
    v >> ((distance & 63) as u32)
}

/// Java `>>>` on long: logical shift, distance masked to 6 bits.
pub fn ushr_i64(v: i64, distance: i32) -> i64 {
    ((v as u64) >> ((distance & 63) as u32)) as i64
}

/// Java `>>>` on int: logical shift, distance masked to 5 bits.
pub fn ushr_i32(v: i32, distance: i32) -> i32 {
    ((v as u32) >> ((distance & 31) as u32)) as i32
}

/// `Integer.toUnsignedLong`.
pub fn to_unsigned_long(v: i32) -> i64 {
    (v as u32) as i64
}

/// `Integer.remainderUnsigned`.
pub fn remainder_unsigned_i32(a: i32, b: i32) -> i32 {
    assert!(b != 0, "ArithmeticException: / by zero");
    ((a as u32) % (b as u32)) as i32
}

/// `Math.abs(int)`: `abs(i32::MIN) == i32::MIN` (still negative, per Math).
pub fn abs_i32(v: i32) -> i32 {
    v.wrapping_abs()
}

/// `Math.max(float, float)`: NaN propagates; +0.0 is greater than -0.0.
pub fn max_f32(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() {
        f32::NAN
    } else if a == b {
        // Distinguish signed zeros: the positive one wins.
        if a.is_sign_negative() && b.is_sign_positive() {
            b
        } else {
            a
        }
    } else if a > b {
        a
    } else {
        b
    }
}

/// `Math.min(float, float)`: NaN propagates; -0.0 is less than +0.0.
pub fn min_f32(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() {
        f32::NAN
    } else if a == b {
        if a.is_sign_positive() && b.is_sign_negative() {
            b
        } else {
            a
        }
    } else if a < b {
        a
    } else {
        b
    }
}

/// `Math.max(double, double)`.
pub fn max_f64(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == b {
        if a.is_sign_negative() && b.is_sign_positive() {
            b
        } else {
            a
        }
    } else if a > b {
        a
    } else {
        b
    }
}

/// `Math.min(double, double)`.
pub fn min_f64(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == b {
        if a.is_sign_positive() && b.is_sign_negative() {
            b
        } else {
            a
        }
    } else if a < b {
        a
    } else {
        b
    }
}

/// `Math.clamp(float, float, float)` (Java 21+): throws
/// IllegalArgumentException if min > max or either bound is NaN; a NaN
/// value returns NaN.
pub fn clamp_f32(value: f32, min: f32, max: f32) -> f32 {
    assert!(
        !min.is_nan() && !max.is_nan() && min <= max,
        "IllegalArgumentException: Math.clamp bounds"
    );
    if value.is_nan() {
        f32::NAN
    } else if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// `Math.clamp(int, int, int)` (Java 21+): throws if min > max.
pub fn clamp_i32(value: i32, min: i32, max: i32) -> i32 {
    assert!(min <= max, "IllegalArgumentException: Math.clamp bounds");
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// `String.hashCode()`: `h = 31*h + c` over UTF-16 code units, wrapping.
pub fn string_hash_code(s: &str) -> i32 {
    let mut h: i32 = 0;
    for unit in s.encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(unit as i32);
    }
    h
}

/// MD5 digest (RFC 1321), needed for Guava `Hashing.md5()` in
/// `RandomSupport.seedFromHashOf`. Straight transcription of the spec;
/// verified against Python `hashlib.md5` vectors in tests.
pub fn md5(input: &[u8]) -> [u8; 16] {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
        0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
        0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
        0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
        0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
        0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
        0xeb86d391,
    ];
    let (mut a0, mut b0, mut c0, mut d0): (u32, u32, u32, u32) =
        (0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476);

    let bit_len = (input.len() as u64).wrapping_mul(8);
    let mut msg = input.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_le_bytes());

    for chunk in msg.as_chunks::<64>().0 {
        let mut m = [0u32; 16];
        for (i, word) in m.iter_mut().enumerate() {
            *word = u32::from_le_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let tmp = d;
            d = c;
            c = b;
            b = b.wrapping_add(
                a.wrapping_add(f)
                    .wrapping_add(K[i])
                    .wrapping_add(m[g])
                    .rotate_left(S[i]),
            );
            a = tmp;
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    let mut out = [0u8; 16];
    out[0..4].copy_from_slice(&a0.to_le_bytes());
    out[4..8].copy_from_slice(&b0.to_le_bytes());
    out[8..12].copy_from_slice(&c0.to_le_bytes());
    out[12..16].copy_from_slice(&d0.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrowing_and_casts() {
        assert_eq!(narrow_i64_to_i32(0x1_0000_0001), 1);
        assert_eq!(narrow_i64_to_i32(-1), -1);
        assert_eq!(narrow_i32_to_i8(128), -128);
        assert_eq!(narrow_i32_to_i8(255), -1);
        assert_eq!(f64_to_i32(f64::NAN), 0);
        assert_eq!(f64_to_i32(1e30), i32::MAX);
        assert_eq!(f64_to_i32(-1e30), i32::MIN);
        assert_eq!(f64_to_i32(-1.9), -1);
        assert_eq!(f64_to_i64(f64::INFINITY), i64::MAX);
        assert_eq!(f32_to_i32(-0.5), 0);
    }

    #[test]
    fn div_rem_floor() {
        assert_eq!(div_i32(-7, 2), -3);
        assert_eq!(rem_i32(-7, 2), -1);
        assert_eq!(div_i32(i32::MIN, -1), i32::MIN);
        assert_eq!(rem_i32(i32::MIN, -1), 0);
        assert_eq!(floor_div_i32(-7, 2), -4);
        assert_eq!(floor_mod_i32(-7, 2), 1);
        assert_eq!(floor_div_i32(7, -2), -4);
        assert_eq!(floor_mod_i32(7, -2), -1);
        assert_eq!(floor_div_i32(i32::MIN, -1), i32::MIN);
        assert_eq!(floor_div_i64(-7, 2), -4);
        assert_eq!(floor_mod_i64(7, -2), -1);
    }

    #[test]
    #[should_panic(expected = "/ by zero")]
    fn div_by_zero_panics() {
        div_i32(1, 0);
    }

    #[test]
    fn shifts_mask_distance() {
        assert_eq!(shr_i64(-16, 2), -4);
        assert_eq!(shr_i64(-16, 66), -4); // 66 & 63 == 2
        assert_eq!(ushr_i64(-1, 60), 15);
        assert_eq!(ushr_i32(-1, 28), 15);
        assert_eq!(ushr_i32(-1, 60), 15); // 60 & 31 == 28
    }

    #[test]
    fn math_max_min_clamp_nan_and_zero() {
        assert!(max_f32(f32::NAN, 1.0).is_nan());
        assert!(min_f64(1.0, f64::NAN).is_nan());
        assert_eq!(max_f32(-0.0, 0.0).to_bits(), 0.0f32.to_bits());
        assert_eq!(min_f32(-0.0, 0.0).to_bits(), (-0.0f32).to_bits());
        assert!(clamp_f32(f32::NAN, 0.0, 1.0).is_nan());
        assert_eq!(clamp_f32(2.0, 0.0, 1.0), 1.0);
        assert_eq!(clamp_i32(-5, 0, 10), 0);
    }

    #[test]
    #[should_panic(expected = "Math.clamp")]
    fn clamp_inverted_bounds_panics() {
        clamp_f32(0.5, 1.0, 0.0);
    }

    #[test]
    fn hash_code_and_md5_vectors() {
        // tools/reference_b2.py (Python transcription / hashlib)
        assert_eq!(string_hash_code(""), 0);
        assert_eq!(string_hash_code("hello"), 99162322);
        assert_eq!(string_hash_code("minecraft:stone"), -1133948840);
        // RFC 1321 / hashlib known digests
        assert_eq!(
            md5(b""),
            [
                0xd4, 0x1d, 0x8c, 0xd9, 0x8f, 0x00, 0xb2, 0x04, 0xe9, 0x80, 0x09, 0x98, 0xec, 0xf8,
                0x42, 0x7e
            ]
        );
        assert_eq!(
            md5(b"abc"),
            [
                0x90, 0x01, 0x50, 0x98, 0x3c, 0xd2, 0x4f, 0xb0, 0xd6, 0x96, 0x3f, 0x7d, 0x28, 0xe1,
                0x7f, 0x72
            ]
        );
    }
}
