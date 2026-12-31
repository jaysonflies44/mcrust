//! B2 tests for java_compat helpers beyond the module unit tests:
//! wrapping/narrowing/div-rem/shift edges from JLS semantics.

use mcrust::java_compat::*;

#[test]
fn wrapping_edges() {
    assert_eq!(narrow_i64_to_i32(i64::MIN), 0);
    assert_eq!(narrow_i32_to_i8(0x1FF), -1);
    assert_eq!(f64_to_i64(-9.9), -9);
    assert_eq!(f64_to_i32(f64::INFINITY), i32::MAX);
    assert_eq!(f32_to_i32(f32::NAN), 0);
    assert_eq!(div_i64(i64::MIN, -1), i64::MIN);
    assert_eq!(rem_i64(-7, 3), -1);
    assert_eq!(floor_div_i64(i64::MIN, -1), i64::MIN);
    assert_eq!(floor_mod_i32(-1, 360), 359);
    assert_eq!(shr_i64(-1, 1), -1);
    assert_eq!(ushr_i64(-1, 1), i64::MAX);
    assert_eq!(to_unsigned_long(-1), 4294967295);
    assert_eq!(remainder_unsigned_i32(-1, 100), 95);
    assert_eq!(abs_i32(-5), 5);
    assert_eq!(string_hash_code("a"), 97);
    // Surrogate pair: U+1F600 = D83D DE00 -> 31*0xD83D + 0xDE00.
    assert_eq!(string_hash_code("\u{1F600}"), 31 * 0xD83D + 0xDE00);
    assert!(max_f64(-0.0, 0.0).is_sign_positive());
    assert!(min_f64(-0.0, 0.0).is_sign_negative());
    assert_eq!(clamp_i32(5, 0, 10), 5);
    // MD5 multi-block input vs hashlib: md5("a"*100)
    let digest = md5(&[b'a'; 100]);
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, "36a92cc94a9e0fa21f625f8bfb007adf");
}
