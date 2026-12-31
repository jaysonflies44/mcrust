//! Port of `net/minecraft/nbt/CompoundTag` — C9,
//! TESTED_PARTIAL. Decompiled individually + bytecode-checked
//! 2026-12-30: id 10, SELF 48 + 36/new entry + key string
//! (28 + 2/char) accounting, payload = named tags terminated
//! by a 0 byte. OG stores a HashMap (iteration order
//! unspecified); the port keeps insertion order in a Vec —
//! deterministic output, recorded deviation. Codec/visitor/
//! merge surface deferred; get*Or defaults mirror OG.

use super::byte_array_tag::ByteArrayTag;
use super::byte_tag::ByteTag;
use super::double_tag::DoubleTag;
use super::float_tag::FloatTag;
use super::int_array_tag::IntArrayTag;
use super::int_tag::IntTag;
use super::list_tag::ListTag;
use super::long_array_tag::LongArrayTag;
use super::long_tag::LongTag;
use super::nbt_accounter::NbtAccounter;
use super::short_tag::ShortTag;
use super::string_tag::{read_utf, write_utf, StringTag};
use super::tag::{Reader, Tag, Writer};

pub const ID: u8 = 10;
pub const SELF_SIZE_IN_BYTES: i32 = 48;
pub const MAP_ENTRY_SIZE_IN_BYTES: i32 = 32;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompoundTag {
    tags: Vec<(String, Tag)>,
}

impl CompoundTag {
    pub fn new() -> Self {
        Self { tags: Vec::new() }
    }

    pub fn load(reader: &mut Reader, accounter: &mut NbtAccounter) -> Result<Self, String> {
        accounter.push_depth()?;
        let result = Self::load_compound(reader, accounter);
        let _ = accounter.pop_depth();
        result
    }

    fn load_compound(reader: &mut Reader, accounter: &mut NbtAccounter) -> Result<Self, String> {
        accounter.account_bytes(SELF_SIZE_IN_BYTES as i64)?;
        let mut values = CompoundTag::new();
        loop {
            let tag_type = reader.read_u8()?;
            if tag_type == 0 {
                break;
            }
            let key = read_utf(reader)?;
            accounter.account_bytes(28)?;
            accounter.account_bytes_count(2, key.encode_utf16().count() as i64)?;
            let tag = Tag::load(tag_type, reader, accounter)?;
            if values.put(&key, tag).is_none() {
                accounter.account_bytes(36)?;
            }
        }
        Ok(values)
    }

    pub fn write(&self, writer: &mut Writer) -> Result<(), String> {
        for (key, tag) in &self.tags {
            write_named_tag(key, tag, writer)?;
        }
        writer.write_u8(0);
        Ok(())
    }

    pub fn size_in_bytes(&self) -> i32 {
        let mut size = SELF_SIZE_IN_BYTES;
        for (key, tag) in &self.tags {
            size += 28 + 2 * key.encode_utf16().count() as i32;
            size += 36;
            size += tag.size_in_bytes();
        }
        size
    }

    pub fn get_id(&self) -> u8 {
        ID
    }
    pub fn size(&self) -> usize {
        self.tags.len()
    }
    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }
    pub fn contains(&self, name: &str) -> bool {
        self.tags.iter().any(|(k, _)| k == name)
    }
    pub fn get(&self, name: &str) -> Option<&Tag> {
        self.tags.iter().find(|(k, _)| k == name).map(|(_, v)| v)
    }
    pub fn key_set(&self) -> Vec<&str> {
        self.tags.iter().map(|(k, _)| k.as_str()).collect()
    }
    pub fn entries(&self) -> &[(String, Tag)] {
        &self.tags
    }
    pub fn remove(&mut self, name: &str) -> Option<Tag> {
        let pos = self.tags.iter().position(|(k, _)| k == name)?;
        Some(self.tags.remove(pos).1)
    }

    /// CompoundTag.put: returns previous value.
    pub fn put(&mut self, name: &str, tag: Tag) -> Option<Tag> {
        if let Some(slot) = self.tags.iter_mut().find(|(k, _)| k == name) {
            return Some(std::mem::replace(&mut slot.1, tag));
        }
        self.tags.push((name.to_string(), tag));
        None
    }
    pub fn put_byte(&mut self, name: &str, value: i8) {
        self.put(name, Tag::Byte(ByteTag::value_of(value)));
    }
    pub fn put_short(&mut self, name: &str, value: i16) {
        self.put(name, Tag::Short(ShortTag::value_of(value)));
    }
    pub fn put_int(&mut self, name: &str, value: i32) {
        self.put(name, Tag::Int(IntTag::value_of(value)));
    }
    pub fn put_long(&mut self, name: &str, value: i64) {
        self.put(name, Tag::Long(LongTag::value_of(value)));
    }
    pub fn put_float(&mut self, name: &str, value: f32) {
        self.put(name, Tag::Float(FloatTag::value_of(value)));
    }
    pub fn put_double(&mut self, name: &str, value: f64) {
        self.put(name, Tag::Double(DoubleTag::value_of(value)));
    }
    pub fn put_string(&mut self, name: &str, value: &str) {
        self.put(name, Tag::String(StringTag::value_of(value.to_string())));
    }
    pub fn put_boolean(&mut self, name: &str, value: bool) {
        self.put_byte(name, i8::from(value));
    }
    pub fn put_byte_array(&mut self, name: &str, value: Vec<i8>) {
        self.put(name, Tag::ByteArray(ByteArrayTag::new(value)));
    }
    pub fn put_int_array(&mut self, name: &str, value: Vec<i32>) {
        self.put(name, Tag::IntArray(IntArrayTag::new(value)));
    }
    pub fn put_long_array(&mut self, name: &str, value: Vec<i64>) {
        self.put(name, Tag::LongArray(LongArrayTag::new(value)));
    }
    pub fn put_compound(&mut self, name: &str, value: CompoundTag) {
        self.put(name, Tag::Compound(value));
    }
    pub fn put_list(&mut self, name: &str, value: ListTag) {
        self.put(name, Tag::List(value));
    }

    pub fn get_byte_or(&self, name: &str, default: i8) -> i8 {
        self.get(name).and_then(|t| t.as_byte()).unwrap_or(default)
    }
    pub fn get_short_or(&self, name: &str, default: i16) -> i16 {
        self.get(name).and_then(|t| t.as_short()).unwrap_or(default)
    }
    pub fn get_int_or(&self, name: &str, default: i32) -> i32 {
        self.get(name).and_then(|t| t.as_int()).unwrap_or(default)
    }
    pub fn get_long_or(&self, name: &str, default: i64) -> i64 {
        self.get(name).and_then(|t| t.as_long()).unwrap_or(default)
    }
    pub fn get_float_or(&self, name: &str, default: f32) -> f32 {
        self.get(name).and_then(|t| t.as_float()).unwrap_or(default)
    }
    pub fn get_double_or(&self, name: &str, default: f64) -> f64 {
        self.get(name)
            .and_then(|t| t.as_double())
            .unwrap_or(default)
    }
    pub fn get_string_or(&self, name: &str, default: &str) -> String {
        self.get(name)
            .and_then(|t| t.as_string())
            .unwrap_or(default)
            .to_string()
    }
    pub fn get_boolean_or(&self, name: &str, default: bool) -> bool {
        self.get(name)
            .and_then(|t| t.as_boolean())
            .unwrap_or(default)
    }
    pub fn get_byte_array(&self, name: &str) -> Option<&[i8]> {
        self.get(name).and_then(|t| t.as_byte_array())
    }
    pub fn get_int_array(&self, name: &str) -> Option<&[i32]> {
        self.get(name).and_then(|t| t.as_int_array())
    }
    pub fn get_long_array(&self, name: &str) -> Option<&[i64]> {
        self.get(name).and_then(|t| t.as_long_array())
    }
    pub fn get_compound(&self, name: &str) -> Option<&CompoundTag> {
        self.get(name).and_then(|t| t.as_compound())
    }
    pub fn get_compound_or_empty(&self, name: &str) -> CompoundTag {
        self.get_compound(name).cloned().unwrap_or_default()
    }
    pub fn get_list(&self, name: &str) -> Option<&ListTag> {
        self.get(name).and_then(|t| t.as_list())
    }
    pub fn get_list_or_empty(&self, name: &str) -> ListTag {
        self.get_list(name).cloned().unwrap_or_default()
    }
}

/// CompoundTag.writeNamedTag: id byte, UTF name, payload;
/// EndTag writes only the id (terminator).
pub fn write_named_tag(name: &str, tag: &Tag, writer: &mut Writer) -> Result<(), String> {
    writer.write_u8(tag.get_id());
    if tag.get_id() != 0 {
        write_utf(writer, name)?;
        tag.write(writer)?;
    }
    Ok(())
}
