//! Port of `net/minecraft/nbt/EndTag` — C9, TESTED_PARTIAL.
//! Id 0, SELF_SIZE_IN_BYTES 8, no payload.

use super::nbt_accounter::NbtAccounter;
use super::tag::{Reader, Writer};

pub const ID: u8 = 0;
pub const SELF_SIZE_IN_BYTES: i32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndTag;

impl EndTag {
    pub fn load(_reader: &mut Reader, accounter: &mut NbtAccounter) -> Result<Self, String> {
        accounter.account_bytes(SELF_SIZE_IN_BYTES as i64)?;
        Ok(EndTag)
    }
    pub fn write(&self, _writer: &mut Writer) {}
    pub fn size_in_bytes(&self) -> i32 {
        SELF_SIZE_IN_BYTES
    }
    pub fn get_id(&self) -> u8 {
        ID
    }
}
