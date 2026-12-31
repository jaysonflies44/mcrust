//! Minimal strict JSON parser (RFC 8259), zero external crates.
//!
//! Scope: exactly what the official Mojang metadata needs — objects,
//! arrays, strings (all escapes incl. `\uXXXX` surrogate pairs),
//! numbers, `true`/`false`/`null`. It is a general parser, not a
//! metadata-shaped hack, but it deliberately has no serialiser, no
//! streaming, and numbers are `f64` (Mojang sizes/hashes-as-strings fit
//! exactly: every published size is far below 2^53, and `as_u64`
//! rejects non-integral or out-of-range values rather than rounding).
//!
//! Strictness choices (all tested): trailing content, trailing commas,
//! leading-zero numbers, unescaped control characters in strings, bad
//! escapes and lone surrogates are errors with a byte position; nesting
//! is capped so hostile input cannot overflow the stack. Duplicate
//! object keys: `get` returns the last, matching common parsers
//! (serde_json/Gson behaviour); Mojang metadata has no duplicates.

use std::fmt;

/// Maximum nesting depth accepted (metadata nests ~4 deep).
pub const MAX_DEPTH: usize = 128;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    /// Insertion-ordered members; lookup via [`Value::get`].
    Object(Vec<(String, Value)>),
}

impl Value {
    /// Last member with this key, if this is an object.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(members) => members.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Value::Array(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, Value)]> {
        match self {
            Value::Object(members) => Some(members),
            _ => None,
        }
    }

    /// Exact non-negative integer value, or `None` if the number is
    /// fractional, negative, non-finite, or above the exactly
    /// representable `f64` integer range (strictly below 2^53, so a
    /// literal like 9007199254740993 that rounds in `f64` is rejected
    /// rather than silently becoming 9007199254740992).
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Value::Number(n)
                if n.is_finite()
                    && *n >= 0.0
                    && n.fract() == 0.0
                    && *n < 9_007_199_254_740_992.0 =>
            {
                Some(*n as u64)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    /// Byte offset into the input where parsing failed.
    pub position: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "JSON parse error at byte {}: {}",
            self.position, self.message
        )
    }
}

impl std::error::Error for ParseError {}

pub fn parse(input: &str) -> Result<Value, ParseError> {
    let mut parser = Parser {
        bytes: input.as_bytes(),
        pos: 0,
    };
    parser.skip_ws();
    let value = parser.parse_value(0)?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(parser.error("trailing content after top-level value"));
    }
    Ok(value)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Parser<'_> {
    fn error(&self, message: &str) -> ParseError {
        ParseError {
            position: self.pos,
            message: message.to_string(),
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, byte: u8, what: &str) -> Result<(), ParseError> {
        if self.peek() == Some(byte) {
            self.pos += 1;
            Ok(())
        } else {
            Err(self.error(what))
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<Value, ParseError> {
        if depth > MAX_DEPTH {
            return Err(self.error("nesting too deep"));
        }
        match self.peek() {
            Some(b'{') => self.parse_object(depth),
            Some(b'[') => self.parse_array(depth),
            Some(b'"') => Ok(Value::String(self.parse_string()?)),
            Some(b't') => self.parse_literal("true", Value::Bool(true)),
            Some(b'f') => self.parse_literal("false", Value::Bool(false)),
            Some(b'n') => self.parse_literal("null", Value::Null),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            _ => Err(self.error("unexpected character, expected a value")),
        }
    }

    fn parse_literal(&mut self, literal: &str, value: Value) -> Result<Value, ParseError> {
        if self.bytes[self.pos..].starts_with(literal.as_bytes()) {
            self.pos += literal.len();
            Ok(value)
        } else {
            Err(self.error("invalid literal"))
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<Value, ParseError> {
        self.expect(b'{', "expected '{'")?;
        let mut members = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Value::Object(members));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(self.error("expected string object key"));
            }
            let key = self.parse_string()?;
            self.skip_ws();
            self.expect(b':', "expected ':' after object key")?;
            self.skip_ws();
            let value = self.parse_value(depth + 1)?;
            members.push((key, value));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Value::Object(members));
                }
                _ => return Err(self.error("expected ',' or '}' in object")),
            }
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<Value, ParseError> {
        self.expect(b'[', "expected '['")?;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Value::Array(items));
        }
        loop {
            self.skip_ws();
            items.push(self.parse_value(depth + 1)?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(self.error("expected ',' or ']' in array")),
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, ParseError> {
        self.expect(b'"', "expected '\"'")?;
        let mut out = String::new();
        loop {
            let byte = self
                .peek()
                .ok_or_else(|| self.error("unterminated string"))?;
            match byte {
                b'"' => {
                    self.pos += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.pos += 1;
                    self.parse_escape(&mut out)?;
                }
                0x00..=0x1f => return Err(self.error("unescaped control character in string")),
                _ => {
                    // Copy one whole UTF-8 scalar. Input is &str, so the
                    // bytes are valid UTF-8; decode the lead byte length.
                    let len = utf8_len(byte);
                    let end = (self.pos + len).min(self.bytes.len());
                    match std::str::from_utf8(&self.bytes[self.pos..end]) {
                        Ok(s) => out.push_str(s),
                        Err(_) => return Err(self.error("invalid UTF-8 in string")),
                    }
                    self.pos = end;
                }
            }
        }
    }

    fn parse_escape(&mut self, out: &mut String) -> Result<(), ParseError> {
        let byte = self
            .peek()
            .ok_or_else(|| self.error("unterminated escape"))?;
        self.pos += 1;
        match byte {
            b'"' => out.push('"'),
            b'\\' => out.push('\\'),
            b'/' => out.push('/'),
            b'b' => out.push('\u{0008}'),
            b'f' => out.push('\u{000c}'),
            b'n' => out.push('\n'),
            b'r' => out.push('\r'),
            b't' => out.push('\t'),
            b'u' => {
                let first = self.parse_hex4()?;
                if (0xd800..0xdc00).contains(&first) {
                    // High surrogate: a \uDC00-\uDFFF must follow.
                    if self.peek() == Some(b'\\') && self.bytes.get(self.pos + 1) == Some(&b'u') {
                        self.pos += 2;
                        let second = self.parse_hex4()?;
                        if (0xdc00..0xe000).contains(&second) {
                            let code = 0x1_0000 + ((first - 0xd800) << 10) + (second - 0xdc00);
                            out.push(
                                char::from_u32(code)
                                    .ok_or_else(|| self.error("invalid surrogate pair"))?,
                            );
                        } else {
                            return Err(self.error("high surrogate not followed by low surrogate"));
                        }
                    } else {
                        return Err(self.error("lone high surrogate in string escape"));
                    }
                } else if (0xdc00..0xe000).contains(&first) {
                    return Err(self.error("lone low surrogate in string escape"));
                } else {
                    out.push(
                        char::from_u32(first).ok_or_else(|| self.error("invalid \\u escape"))?,
                    );
                }
            }
            _ => return Err(self.error("invalid escape character")),
        }
        Ok(())
    }

    fn parse_hex4(&mut self) -> Result<u32, ParseError> {
        let mut value: u32 = 0;
        for _ in 0..4 {
            let byte = self
                .peek()
                .ok_or_else(|| self.error("unterminated \\u escape"))?;
            let digit = (byte as char)
                .to_digit(16)
                .ok_or_else(|| self.error("invalid hex digit in \\u escape"))?;
            value = value * 16 + digit;
            self.pos += 1;
        }
        Ok(value)
    }

    fn parse_number(&mut self) -> Result<Value, ParseError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        // Integer part: 0 | [1-9][0-9]*
        match self.peek() {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(self.error("invalid number")),
        }
        // Fraction.
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.error("expected digit after decimal point"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        // Exponent.
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.error("expected digit in exponent"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| self.error("invalid number encoding"))?;
        text.parse::<f64>()
            .map(Value::Number)
            .map_err(|_| self.error("number out of range"))
    }
}

fn utf8_len(lead: u8) -> usize {
    if lead < 0x80 {
        1
    } else if lead >> 5 == 0b110 {
        2
    } else if lead >> 4 == 0b1110 {
        3
    } else {
        4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_metadata_shaped_document() {
        let value = parse(
            r#"{"id":"26.4.1","assetIndex":{"id":"36","size":626816,
                "totalSize":485393412},"virtual":false,"tags":["a",1,null]}"#,
        )
        .unwrap();
        assert_eq!(value.get("id").unwrap().as_str(), Some("26.4.1"));
        let index = value.get("assetIndex").unwrap();
        assert_eq!(index.get("size").unwrap().as_u64(), Some(626816));
        assert_eq!(index.get("totalSize").unwrap().as_u64(), Some(485393412));
        assert_eq!(value.get("virtual").unwrap().as_bool(), Some(false));
        assert_eq!(value.get("tags").unwrap().as_array().unwrap().len(), 3);
        assert_eq!(value.get("missing"), None);
    }

    #[test]
    fn strings_escapes_and_surrogates() {
        let value = parse(r#""a\nb\"c\\d\/eAé\ud83d\ude00""#).unwrap();
        assert_eq!(value.as_str(), Some("a\nb\"c\\d/eAé\u{1f600}"));
        assert!(parse(r#""\ud83d""#).is_err(), "lone high surrogate");
        assert!(parse(r#""\ude00""#).is_err(), "lone low surrogate");
        assert!(parse(r#""\x""#).is_err(), "bad escape");
        assert!(parse("\"\u{0001}\"").is_err(), "raw control character");
        assert!(parse(r#""unterminated"#).is_err());
    }

    #[test]
    fn numbers_and_as_u64_exactness() {
        assert_eq!(parse("0").unwrap().as_u64(), Some(0));
        assert_eq!(parse("-0").unwrap().as_u64(), Some(0));
        assert_eq!(parse("1e3").unwrap().as_u64(), Some(1000));
        assert_eq!(parse("1.5").unwrap().as_u64(), None);
        assert_eq!(parse("-1").unwrap().as_u64(), None);
        assert_eq!(parse("9007199254740993").unwrap().as_u64(), None);
        for bad in ["01", "-", "1.", "1e", ".5", "+1", "NaN", "Infinity"] {
            assert!(parse(bad).is_err(), "{bad} must be rejected");
        }
    }

    #[test]
    fn structural_errors_are_reported_with_position() {
        for bad in [
            "",
            "{",
            "[1,]",
            "{\"a\":1,}",
            "{a:1}",
            "{\"a\" 1}",
            "[1 2]",
            "tru",
            "true false",
            "{} garbage",
        ] {
            let err = parse(bad).unwrap_err();
            assert!(err.position <= bad.len(), "{bad}: {err}");
        }
        // Duplicate keys: last wins (documented).
        let value = parse(r#"{"a":1,"a":2}"#).unwrap();
        assert_eq!(value.get("a").unwrap().as_u64(), Some(2));
        // Empty containers and whitespace.
        assert_eq!(parse("  { } ").unwrap(), Value::Object(vec![]));
        assert_eq!(parse("\n[\t]\r").unwrap(), Value::Array(vec![]));
    }

    #[test]
    fn depth_cap_rejects_hostile_nesting() {
        let deep = "[".repeat(MAX_DEPTH + 10);
        assert!(parse(&deep).is_err());
        let ok = format!("{}1{}", "[".repeat(32), "]".repeat(32));
        assert!(parse(&ok).is_ok());
    }
}
