//! Port of `net/minecraft/nbt/StringTag` — C9,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30: id 8, SELF_SIZE_IN_BYTES 36 + 2/char (UTF-16
//! code units), payload = DataOutput.writeUTF (u16 length +
//! modified UTF-8). Codecs/visitor deferred.
//!
//! Modified UTF-8 (Java DataOutput.writeUTF / readUTF):
//! U+0001..U+007F one byte; U+0000 and U+0080..U+07FF two
//! bytes (NUL as C0 80); everything else three bytes per
//! UTF-16 code unit (surrogates encoded individually, so
//! astral characters take 6 bytes, never 4-byte UTF-8).

use super::nbt_accounter::NbtAccounter;
use super::tag::{Reader, Writer};

pub const ID: u8 = 8;
pub const SELF_SIZE_IN_BYTES: i32 = 36;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StringTag {
    pub value: String,
}

impl StringTag {
    pub fn value_of(value: String) -> Self {
        Self { value }
    }
    pub fn load(reader: &mut Reader, accounter: &mut NbtAccounter) -> Result<Self, String> {
        let data = read_utf(reader)?;
        accounter.account_bytes(SELF_SIZE_IN_BYTES as i64)?;
        accounter.account_bytes_count(2, data.encode_utf16().count() as i64)?;
        Ok(Self { value: data })
    }
    pub fn write(&self, writer: &mut Writer) -> Result<(), String> {
        write_utf(writer, &self.value)
    }
    pub fn size_in_bytes(&self) -> i32 {
        SELF_SIZE_IN_BYTES + 2 * self.value.encode_utf16().count() as i32
    }
    pub fn get_id(&self) -> u8 {
        ID
    }
    /// StringTag.skipString: skip u16 length + that many bytes.
    pub fn skip_string(reader: &mut Reader) -> Result<(), String> {
        let len = reader.read_u16()? as usize;
        reader.skip_bytes(len)
    }
}

/// Encode as Java modified UTF-8 bytes (without length).
pub fn encode_modified_utf8(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for unit in s.encode_utf16() {
        match unit {
            0x0001..=0x007F => out.push(unit as u8),
            0x0000 | 0x0080..=0x07FF => {
                out.push(0xC0 | (unit >> 6) as u8);
                out.push(0x80 | (unit & 0x3F) as u8);
            }
            _ => {
                out.push(0xE0 | (unit >> 12) as u8);
                out.push(0x80 | ((unit >> 6) & 0x3F) as u8);
                out.push(0x80 | (unit & 0x3F) as u8);
            }
        }
    }
    out
}

/// Decode Java modified UTF-8. Rejects 4-byte sequences and
/// malformed continuations (Java readUTF throws
/// UTFDataFormatException); unpaired surrogates are replaced
/// with U+FFFD (Rust String cannot hold them; Java would
/// keep them — recorded deviation, save data we write never
/// contains them).
pub fn decode_modified_utf8(bytes: &[u8]) -> Result<String, String> {
    let mut units: Vec<u16> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b < 0x80 {
            units.push(b as u16);
            i += 1;
        } else if b & 0xE0 == 0xC0 {
            if i + 1 >= bytes.len() || bytes[i + 1] & 0xC0 != 0x80 {
                return Err("malformed modified UTF-8 (2-byte sequence)".to_string());
            }
            units.push(((b as u16 & 0x1F) << 6) | (bytes[i + 1] as u16 & 0x3F));
            i += 2;
        } else if b & 0xF0 == 0xE0 {
            if i + 2 >= bytes.len() || bytes[i + 1] & 0xC0 != 0x80 || bytes[i + 2] & 0xC0 != 0x80 {
                return Err("malformed modified UTF-8 (3-byte sequence)".to_string());
            }
            units.push(
                ((b as u16 & 0x0F) << 12)
                    | ((bytes[i + 1] as u16 & 0x3F) << 6)
                    | (bytes[i + 2] as u16 & 0x3F),
            );
            i += 3;
        } else {
            return Err(format!(
                "malformed modified UTF-8 (lead byte {b:#04x}; 4-byte forms are not modified UTF-8)"
            ));
        }
    }
    Ok(String::from_utf16_lossy(&units))
}

/// DataOutput.writeUTF: u16 byte length + modified UTF-8.
/// Java throws UTFDataFormatException past 65535 bytes.
pub fn write_utf(writer: &mut Writer, s: &str) -> Result<(), String> {
    let bytes = encode_modified_utf8(s);
    if bytes.len() > 0xFFFF {
        return Err(format!(
            "encoded string too long: {} bytes (max 65535)",
            bytes.len()
        ));
    }
    writer.write_u16(bytes.len() as u16);
    writer.write_bytes(&bytes);
    Ok(())
}

/// DataInput.readUTF.
pub fn read_utf(reader: &mut Reader) -> Result<String, String> {
    let len = reader.read_u16()? as usize;
    let bytes = reader.read_bytes(len)?;
    decode_modified_utf8(bytes)
}

/// Free-function form of StringTag.skipString for NbtIo.
pub fn skip_string_pub(reader: &mut Reader) -> Result<(), String> {
    StringTag::skip_string(reader)
}
