//! Port of `net/minecraft/nbt/LongTag` — C9, TESTED_PARTIAL.
//! Decompiled individually + bytecode-checked 2026-12-30:
//! id 4, SELF_SIZE_IN_BYTES 16, big-endian payload.
//! Value cache / codecs / visitor surface deferred.

use super::nbt_accounter::NbtAccounter;
use super::tag::{Reader, Writer};

pub const ID: u8 = 4;
pub const SELF_SIZE_IN_BYTES: i32 = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LongTag {
    pub value: i64,
}

impl LongTag {
    pub fn value_of(value: i64) -> Self {
        Self { value }
    }
    pub fn load(reader: &mut Reader, accounter: &mut NbtAccounter) -> Result<Self, String> {
        accounter.account_bytes(SELF_SIZE_IN_BYTES as i64)?;
        Ok(Self {
            value: reader.read_i64()?,
        })
    }
    pub fn write(&self, writer: &mut Writer) {
        writer.write_i64(self.value);
    }
    pub fn size_in_bytes(&self) -> i32 {
        SELF_SIZE_IN_BYTES
    }
    pub fn get_id(&self) -> u8 {
        ID
    }

    pub fn byte_value(&self) -> i8 {
        self.value as i8
    }
    pub fn short_value(&self) -> i16 {
        self.value as i16
    }
    pub fn int_value(&self) -> i32 {
        self.value as i32
    }
    pub fn long_value(&self) -> i64 {
        self.value
    }
    pub fn float_value(&self) -> f32 {
        self.value as f32
    }
    pub fn double_value(&self) -> f64 {
        self.value as f64
    }
}
