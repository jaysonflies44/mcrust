//! C8 subset port of
//! `net.minecraft.world.level.levelgen.WorldOptions`
//! (tools/evidence_c8.py): parseSeed trims, empty -> none,
//! Long.parseLong, else String.hashCode widened; randomSeed
//! is RandomSource.create().nextLong(). Codecs deferred.

use crate::java_compat::string_hash_code;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldOptions {
    pub seed: i64,
    pub generate_structures: bool,
    pub generate_bonus_chest: bool,
}

impl WorldOptions {
    pub fn new(seed: i64, generate_structures: bool, generate_bonus_chest: bool) -> Self {
        Self {
            seed,
            generate_structures,
            generate_bonus_chest,
        }
    }
    pub fn parse_seed(seed_string: &str) -> Option<i64> {
        let trimmed = seed_string.trim();
        if trimmed.is_empty() {
            return None;
        }
        match parse_java_long(trimmed) {
            Some(v) => Some(v),
            None => Some(string_hash_code(trimmed) as i64),
        }
    }
}

/// Java Long.parseLong: optional sign, digits only, range
/// checked; anything else is NumberFormatException.
pub fn parse_java_long(s: &str) -> Option<i64> {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let (sign, digits) = match bytes[0] {
        b'-' => (-1i128, &s[1..]),
        b'+' => (1i128, &s[1..]),
        _ => (1i128, s),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut value: i128 = 0;
    for b in digits.bytes() {
        value = value * 10 + (b - b'0') as i128;
        if value > (i64::MAX as i128) + 1 {
            return None;
        }
    }
    let signed = sign * value;
    if signed < i64::MIN as i128 || signed > i64::MAX as i128 {
        None
    } else {
        Some(signed as i64)
    }
}
