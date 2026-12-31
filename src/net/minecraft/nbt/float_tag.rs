//! Port of `net/minecraft/nbt/FloatTag` — C9, TESTED_PARTIAL.
//! Decompiled individually + bytecode-checked 2026-12-30:
//! id 5, SELF_SIZE_IN_BYTES 12, big-endian payload.
//! Value cache / codecs / visitor surface deferred.

use super::nbt_accounter::NbtAccounter;
use super::tag::{Reader, Writer};

pub const ID: u8 = 5;
pub const SELF_SIZE_IN_BYTES: i32 = 12;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatTag {
    pub value: f32,
}

impl FloatTag {
    pub fn value_of(value: f32) -> Self {
        Self { value }
    }
    pub fn load(reader: &mut Reader, accounter: &mut NbtAccounter) -> Result<Self, String> {
        accounter.account_bytes(SELF_SIZE_IN_BYTES as i64)?;
        Ok(Self {
            value: reader.read_f32()?,
        })
    }
    pub fn write(&self, writer: &mut Writer) {
        writer.write_f32(self.value);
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
        self.value as i64
    }
    pub fn float_value(&self) -> f32 {
        self.value
    }
    pub fn double_value(&self) -> f64 {
        self.value as f64
    }
}
