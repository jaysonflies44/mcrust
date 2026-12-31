//! Port of `net/minecraft/nbt/Tag` (+ TagTypes dispatch) —
//! C9, TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-30: ids END 0, BYTE 1, SHORT 2,
//! INT 3, LONG 4, FLOAT 5, DOUBLE 6, BYTE_ARRAY 7, STRING 8,
//! LIST 9, COMPOUND 10, INT_ARRAY 11, LONG_ARRAY 12;
//! MAX_DEPTH 512; accounting constants OBJECT_HEADER 8,
//! ARRAY_HEADER 12, OBJECT_REFERENCE 4, STRING_SIZE 28.
//! Visitor/codec surface deferred. The sealed Java hierarchy
//! is a Rust enum wrapping each ported tag struct; payload
//! read/write dispatch mirrors TagType.load/write.

use super::byte_array_tag::ByteArrayTag;
use super::byte_tag::ByteTag;
use super::compound_tag::CompoundTag;
use super::double_tag::DoubleTag;
use super::end_tag::EndTag;
use super::float_tag::FloatTag;
use super::int_array_tag::IntArrayTag;
use super::int_tag::IntTag;
use super::list_tag::ListTag;
use super::long_array_tag::LongArrayTag;
use super::long_tag::LongTag;
use super::nbt_accounter::NbtAccounter;
use super::short_tag::ShortTag;
use super::string_tag::StringTag;

pub const TAG_END: u8 = 0;
pub const TAG_BYTE: u8 = 1;
pub const TAG_SHORT: u8 = 2;
pub const TAG_INT: u8 = 3;
pub const TAG_LONG: u8 = 4;
pub const TAG_FLOAT: u8 = 5;
pub const TAG_DOUBLE: u8 = 6;
pub const TAG_BYTE_ARRAY: u8 = 7;
pub const TAG_STRING: u8 = 8;
pub const TAG_LIST: u8 = 9;
pub const TAG_COMPOUND: u8 = 10;
pub const TAG_INT_ARRAY: u8 = 11;
pub const TAG_LONG_ARRAY: u8 = 12;
pub const MAX_DEPTH: i32 = 512;

/// Big-endian payload reader (java.io.DataInput subset).
pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }
    pub fn position(&self) -> usize {
        self.pos
    }
    pub fn read_bytes(&mut self, len: usize) -> Result<&'a [u8], String> {
        if self.remaining() < len {
            return Err(format!(
                "NBT truncated: need {len} bytes, {} remain",
                self.remaining()
            ));
        }
        let out = &self.data[self.pos..self.pos + len];
        self.pos += len;
        Ok(out)
    }
    pub fn skip_bytes(&mut self, len: usize) -> Result<(), String> {
        self.read_bytes(len).map(|_| ())
    }
    pub fn read_u8(&mut self) -> Result<u8, String> {
        Ok(self.read_bytes(1)?[0])
    }
    pub fn read_i8(&mut self) -> Result<i8, String> {
        Ok(self.read_u8()? as i8)
    }
    pub fn read_u16(&mut self) -> Result<u16, String> {
        let b = self.read_bytes(2)?;
        Ok(u16::from_be_bytes([b[0], b[1]]))
    }
    pub fn read_i16(&mut self) -> Result<i16, String> {
        Ok(self.read_u16()? as i16)
    }
    pub fn read_i32(&mut self) -> Result<i32, String> {
        let b = self.read_bytes(4)?;
        Ok(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }
    pub fn read_i64(&mut self) -> Result<i64, String> {
        let b = self.read_bytes(8)?;
        Ok(i64::from_be_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }
    pub fn read_f32(&mut self) -> Result<f32, String> {
        Ok(f32::from_bits(self.read_i32()? as u32))
    }
    pub fn read_f64(&mut self) -> Result<f64, String> {
        Ok(f64::from_bits(self.read_i64()? as u64))
    }
}

/// Big-endian payload writer (java.io.DataOutput subset).
#[derive(Default)]
pub struct Writer {
    pub out: Vec<u8>,
}

impl Writer {
    pub fn new() -> Self {
        Self { out: Vec::new() }
    }
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        self.out.extend_from_slice(bytes);
    }
    pub fn write_u8(&mut self, v: u8) {
        self.out.push(v);
    }
    pub fn write_i8(&mut self, v: i8) {
        self.out.push(v as u8);
    }
    pub fn write_u16(&mut self, v: u16) {
        self.out.extend_from_slice(&v.to_be_bytes());
    }
    pub fn write_i16(&mut self, v: i16) {
        self.out.extend_from_slice(&v.to_be_bytes());
    }
    pub fn write_i32(&mut self, v: i32) {
        self.out.extend_from_slice(&v.to_be_bytes());
    }
    pub fn write_i64(&mut self, v: i64) {
        self.out.extend_from_slice(&v.to_be_bytes());
    }
    pub fn write_f32(&mut self, v: f32) {
        self.out.extend_from_slice(&v.to_bits().to_be_bytes());
    }
    pub fn write_f64(&mut self, v: f64) {
        self.out.extend_from_slice(&v.to_bits().to_be_bytes());
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tag {
    End(EndTag),
    Byte(ByteTag),
    Short(ShortTag),
    Int(IntTag),
    Long(LongTag),
    Float(FloatTag),
    Double(DoubleTag),
    ByteArray(ByteArrayTag),
    String(StringTag),
    List(ListTag),
    Compound(CompoundTag),
    IntArray(IntArrayTag),
    LongArray(LongArrayTag),
}

impl Tag {
    pub fn get_id(&self) -> u8 {
        match self {
            Tag::End(_) => TAG_END,
            Tag::Byte(_) => TAG_BYTE,
            Tag::Short(_) => TAG_SHORT,
            Tag::Int(_) => TAG_INT,
            Tag::Long(_) => TAG_LONG,
            Tag::Float(_) => TAG_FLOAT,
            Tag::Double(_) => TAG_DOUBLE,
            Tag::ByteArray(_) => TAG_BYTE_ARRAY,
            Tag::String(_) => TAG_STRING,
            Tag::List(_) => TAG_LIST,
            Tag::Compound(_) => TAG_COMPOUND,
            Tag::IntArray(_) => TAG_INT_ARRAY,
            Tag::LongArray(_) => TAG_LONG_ARRAY,
        }
    }

    pub fn size_in_bytes(&self) -> i32 {
        match self {
            Tag::End(t) => t.size_in_bytes(),
            Tag::Byte(t) => t.size_in_bytes(),
            Tag::Short(t) => t.size_in_bytes(),
            Tag::Int(t) => t.size_in_bytes(),
            Tag::Long(t) => t.size_in_bytes(),
            Tag::Float(t) => t.size_in_bytes(),
            Tag::Double(t) => t.size_in_bytes(),
            Tag::ByteArray(t) => t.size_in_bytes(),
            Tag::String(t) => t.size_in_bytes(),
            Tag::List(t) => t.size_in_bytes(),
            Tag::Compound(t) => t.size_in_bytes(),
            Tag::IntArray(t) => t.size_in_bytes(),
            Tag::LongArray(t) => t.size_in_bytes(),
        }
    }

    /// Tag.write(DataOutput): payload only, no id/name.
    /// String payloads can fail past 65535 encoded bytes
    /// (writeUTF limit); NbtIo's fallback writes "" instead —
    /// see nbt_io::write_unnamed_tag_with_fallback.
    pub fn write(&self, writer: &mut Writer) -> Result<(), String> {
        match self {
            Tag::End(t) => t.write(writer),
            Tag::Byte(t) => t.write(writer),
            Tag::Short(t) => t.write(writer),
            Tag::Int(t) => t.write(writer),
            Tag::Long(t) => t.write(writer),
            Tag::Float(t) => t.write(writer),
            Tag::Double(t) => t.write(writer),
            Tag::ByteArray(t) => t.write(writer),
            Tag::String(t) => t.write(writer)?,
            Tag::List(t) => t.write(writer)?,
            Tag::Compound(t) => t.write(writer)?,
            Tag::IntArray(t) => t.write(writer),
            Tag::LongArray(t) => t.write(writer),
        }
        Ok(())
    }

    /// TagTypes.getType(id).load(input, accounter). Unknown
    /// ids produce TagType.createInvalid in OG, whose load
    /// throws; mirrored as an error naming the id.
    pub fn load(id: u8, reader: &mut Reader, accounter: &mut NbtAccounter) -> Result<Tag, String> {
        Ok(match id {
            TAG_END => Tag::End(EndTag::load(reader, accounter)?),
            TAG_BYTE => Tag::Byte(ByteTag::load(reader, accounter)?),
            TAG_SHORT => Tag::Short(ShortTag::load(reader, accounter)?),
            TAG_INT => Tag::Int(IntTag::load(reader, accounter)?),
            TAG_LONG => Tag::Long(LongTag::load(reader, accounter)?),
            TAG_FLOAT => Tag::Float(FloatTag::load(reader, accounter)?),
            TAG_DOUBLE => Tag::Double(DoubleTag::load(reader, accounter)?),
            TAG_BYTE_ARRAY => Tag::ByteArray(ByteArrayTag::load(reader, accounter)?),
            TAG_STRING => Tag::String(StringTag::load(reader, accounter)?),
            TAG_LIST => Tag::List(ListTag::load(reader, accounter)?),
            TAG_COMPOUND => Tag::Compound(CompoundTag::load(reader, accounter)?),
            TAG_INT_ARRAY => Tag::IntArray(IntArrayTag::load(reader, accounter)?),
            TAG_LONG_ARRAY => Tag::LongArray(LongArrayTag::load(reader, accounter)?),
            other => return Err(format!("Invalid tag id: {other}")),
        })
    }

    pub fn as_string(&self) -> Option<&str> {
        match self {
            Tag::String(t) => Some(&t.value),
            _ => None,
        }
    }
    pub fn as_byte(&self) -> Option<i8> {
        self.as_number_i64().map(|v| v as i8)
    }
    pub fn as_short(&self) -> Option<i16> {
        self.as_number_i64().map(|v| v as i16)
    }
    pub fn as_int(&self) -> Option<i32> {
        self.as_number_i64().map(|v| v as i32)
    }
    pub fn as_long(&self) -> Option<i64> {
        self.as_number_i64()
    }
    fn as_number_i64(&self) -> Option<i64> {
        match self {
            Tag::Byte(t) => Some(t.value as i64),
            Tag::Short(t) => Some(t.value as i64),
            Tag::Int(t) => Some(t.value as i64),
            Tag::Long(t) => Some(t.value),
            Tag::Float(t) => Some(t.value as i64),
            Tag::Double(t) => Some(t.value as i64),
            _ => None,
        }
    }
    pub fn as_float(&self) -> Option<f32> {
        match self {
            Tag::Float(t) => Some(t.value),
            Tag::Double(t) => Some(t.value as f32),
            _ => self.as_number_i64().map(|v| v as f32),
        }
    }
    pub fn as_double(&self) -> Option<f64> {
        match self {
            Tag::Float(t) => Some(t.value as f64),
            Tag::Double(t) => Some(t.value),
            _ => self.as_number_i64().map(|v| v as f64),
        }
    }
    pub fn as_boolean(&self) -> Option<bool> {
        self.as_byte().map(|b| b != 0)
    }
    pub fn as_byte_array(&self) -> Option<&[i8]> {
        match self {
            Tag::ByteArray(t) => Some(&t.data),
            _ => None,
        }
    }
    pub fn as_int_array(&self) -> Option<&[i32]> {
        match self {
            Tag::IntArray(t) => Some(&t.data),
            _ => None,
        }
    }
    pub fn as_long_array(&self) -> Option<&[i64]> {
        match self {
            Tag::LongArray(t) => Some(&t.data),
            _ => None,
        }
    }
    pub fn as_compound(&self) -> Option<&CompoundTag> {
        match self {
            Tag::Compound(t) => Some(t),
            _ => None,
        }
    }
    pub fn as_list(&self) -> Option<&ListTag> {
        match self {
            Tag::List(t) => Some(t),
            _ => None,
        }
    }
}
