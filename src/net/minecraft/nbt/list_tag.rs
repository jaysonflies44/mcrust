//! Port of `net/minecraft/nbt/ListTag` — C9, TESTED_PARTIAL.
//! Decompiled individually + bytecode-checked 2026-12-30:
//! id 9, SELF 36 + 4/element accounting, payload = element
//! type byte + i32 count + payloads. Heterogeneous lists
//! write as compound elements with non-compound values
//! wrapped in {"": value} and unwrap on load (identifyRaw-
//! ElementType / wrapIfNeeded / addAndUnwrap, traced).
//! "Missing type on ListTag" when type 0 with count > 0.

use super::compound_tag::CompoundTag;
use super::nbt_accounter::NbtAccounter;
use super::tag::{Reader, Tag, Writer, TAG_COMPOUND};

pub const ID: u8 = 9;
pub const SELF_SIZE_IN_BYTES: i32 = 36;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListTag {
    list: Vec<Tag>,
}

impl ListTag {
    pub fn new() -> Self {
        Self { list: Vec::new() }
    }
    pub fn from_vec(list: Vec<Tag>) -> Self {
        Self { list }
    }

    pub fn load(reader: &mut Reader, accounter: &mut NbtAccounter) -> Result<Self, String> {
        accounter.push_depth()?;
        let result = Self::load_list(reader, accounter);
        let _ = accounter.pop_depth();
        result
    }

    fn load_list(reader: &mut Reader, accounter: &mut NbtAccounter) -> Result<Self, String> {
        accounter.account_bytes(SELF_SIZE_IN_BYTES as i64)?;
        let type_id = reader.read_u8()?;
        let count = reader.read_i32()?;
        if type_id == 0 && count > 0 {
            return Err("Missing type on ListTag".to_string());
        }
        accounter.account_bytes_count(4, count as i64)?;
        if count < 0 {
            return Err(format!("ListTag count is negative: {count}"));
        }
        let mut list = ListTag::new();
        for _ in 0..count {
            let tag = Tag::load(type_id, reader, accounter)?;
            list.add_and_unwrap(tag);
        }
        Ok(list)
    }

    pub fn write(&self, writer: &mut Writer) -> Result<(), String> {
        let element_type = self.identify_raw_element_type();
        writer.write_u8(element_type);
        writer.write_i32(self.list.len() as i32);
        for element in &self.list {
            wrap_if_needed(element_type, element).write(writer)?;
        }
        Ok(())
    }

    pub fn identify_raw_element_type(&self) -> u8 {
        let mut homogenous = 0u8;
        for element in &self.list {
            let element_type = element.get_id();
            if homogenous == 0 {
                homogenous = element_type;
            } else if homogenous != element_type {
                return TAG_COMPOUND;
            }
        }
        homogenous
    }

    pub fn add_and_unwrap(&mut self, tag: Tag) {
        match tag {
            Tag::Compound(compound) => self.list.push(try_unwrap(compound)),
            other => self.list.push(other),
        }
    }

    pub fn add(&mut self, tag: Tag) {
        self.list.push(tag);
    }
    pub fn size(&self) -> usize {
        self.list.len()
    }
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
    pub fn get(&self, index: usize) -> Option<&Tag> {
        self.list.get(index)
    }
    pub fn iter(&self) -> std::slice::Iter<'_, Tag> {
        self.list.iter()
    }
    pub fn get_compound(&self, index: usize) -> Option<&CompoundTag> {
        self.list.get(index).and_then(|t| t.as_compound())
    }
    pub fn get_string_or(&self, index: usize, default: &str) -> String {
        self.list
            .get(index)
            .and_then(|t| t.as_string())
            .unwrap_or(default)
            .to_string()
    }

    pub fn size_in_bytes(&self) -> i32 {
        let mut size = SELF_SIZE_IN_BYTES + 4 * self.list.len() as i32;
        for child in &self.list {
            size += child.size_in_bytes();
        }
        size
    }
    pub fn get_id(&self) -> u8 {
        ID
    }
}

fn try_unwrap(tag: CompoundTag) -> Tag {
    if tag.size() == 1 {
        if let Some(value) = tag.get("") {
            return value.clone();
        }
    }
    Tag::Compound(tag)
}

fn is_wrapper(tag: &CompoundTag) -> bool {
    tag.size() == 1 && tag.contains("")
}

fn wrap_if_needed(element_type: u8, tag: &Tag) -> Tag {
    if element_type != TAG_COMPOUND {
        return tag.clone();
    }
    match tag {
        Tag::Compound(compound) if !is_wrapper(compound) => tag.clone(),
        _ => {
            let mut wrapper = CompoundTag::new();
            wrapper.put("", tag.clone());
            Tag::Compound(wrapper)
        }
    }
}
