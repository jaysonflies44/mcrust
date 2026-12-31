//! Port of `net/minecraft/nbt/IntArrayTag` — C9, TESTED_PARTIAL.
//! Decompiled individually + bytecode-checked 2026-12-30:
//! id 11, SELF_SIZE_IN_BYTES 24 + 4/entry, payload =
//! i32 length + big-endian entries. CollectionTag element
//! accessors / codecs deferred.

use super::nbt_accounter::NbtAccounter;
use super::tag::{Reader, Writer};

pub const ID: u8 = 11;
pub const SELF_SIZE_IN_BYTES: i32 = 24;

#[derive(Clone, Debug, PartialEq)]
pub struct IntArrayTag {
    pub data: Vec<i32>,
}

impl IntArrayTag {
    pub fn new(data: Vec<i32>) -> Self {
        Self { data }
    }
    pub fn load(reader: &mut Reader, accounter: &mut NbtAccounter) -> Result<Self, String> {
        accounter.account_bytes(SELF_SIZE_IN_BYTES as i64)?;
        let length = reader.read_i32()?;
        accounter.account_bytes_count(4, length as i64)?;
        if length < 0 {
            return Err(format!("IntArrayTag length is negative: {length}"));
        }
        let mut data = Vec::with_capacity((length as usize).min(reader.remaining() / 4 + 1));
        for _ in 0..length {
            data.push(reader.read_i32()?);
        }
        Ok(Self { data })
    }
    pub fn write(&self, writer: &mut Writer) {
        writer.write_i32(self.data.len() as i32);
        for &v in &self.data {
            writer.write_i32(v);
        }
    }
    pub fn size_in_bytes(&self) -> i32 {
        SELF_SIZE_IN_BYTES + 4 * self.data.len() as i32
    }
    pub fn get_id(&self) -> u8 {
        ID
    }
    pub fn size(&self) -> usize {
        self.data.len()
    }
}
