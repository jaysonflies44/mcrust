//! Port of `net/minecraft/nbt/NbtIo` — C9, TESTED_PARTIAL.
//! Decompiled individually + bytecode-checked 2026-12-30:
//! root = unnamed tag (id byte + writeUTF("") + payload),
//! read skips the root name, root must be compound
//! ("Root tag must be a named compound tag"), compressed
//! form is gzip (GZIPInput/OutputStream), path writes use
//! SYNC|WRITE|CREATE|TRUNCATE in OG — the port writes the
//! same bytes; atomic temp+rename lives in the storage
//! layer (LevelStorageSource subset) as in OG saveLevelData.
//! StreamTagVisitor parse surface deferred.

use std::path::Path;

use super::compound_tag::CompoundTag;
use super::nbt_accounter::NbtAccounter;
use super::string_tag::{skip_string_pub, write_utf};
use super::tag::{Reader, Tag, Writer};
use crate::platform::deflate::{gzip_compress, gzip_decompress};

/// NbtIo.writeUnnamedTag.
pub fn write_unnamed_tag(tag: &Tag, writer: &mut Writer) -> Result<(), String> {
    writer.write_u8(tag.get_id());
    if tag.get_id() != 0 {
        write_utf(writer, "")?;
        tag.write(writer)?;
    }
    Ok(())
}

/// NbtIo.write (compound root, uncompressed bytes).
pub fn write(tag: &CompoundTag) -> Result<Vec<u8>, String> {
    let mut writer = Writer::new();
    write_unnamed_tag(&Tag::Compound(tag.clone()), &mut writer)?;
    Ok(writer.out)
}

/// NbtIo.read(DataInput, accounter).
pub fn read(data: &[u8], accounter: &mut NbtAccounter) -> Result<CompoundTag, String> {
    match read_unnamed_tag(data, accounter)? {
        Tag::Compound(compound) => Ok(compound),
        _ => Err("Root tag must be a named compound tag".to_string()),
    }
}

/// NbtIo.readUnnamedTag.
pub fn read_unnamed_tag(data: &[u8], accounter: &mut NbtAccounter) -> Result<Tag, String> {
    let mut reader = Reader::new(data);
    let tag_type = reader.read_u8()?;
    if tag_type == 0 {
        return Ok(Tag::End(super::end_tag::EndTag));
    }
    skip_string_pub(&mut reader)?;
    Tag::load(tag_type, &mut reader, accounter)
}

/// NbtIo.readAnyTag: id byte + payload, no name.
pub fn read_any_tag(data: &[u8], accounter: &mut NbtAccounter) -> Result<Tag, String> {
    let mut reader = Reader::new(data);
    let tag_type = reader.read_u8()?;
    if tag_type == 0 {
        return Ok(Tag::End(super::end_tag::EndTag));
    }
    Tag::load(tag_type, &mut reader, accounter)
}

/// NbtIo.writeAnyTag.
pub fn write_any_tag(tag: &Tag) -> Result<Vec<u8>, String> {
    let mut writer = Writer::new();
    writer.write_u8(tag.get_id());
    if tag.get_id() != 0 {
        tag.write(&mut writer)?;
    }
    Ok(writer.out)
}

/// NbtIo.writeCompressed: gzip of the unnamed-root bytes.
pub fn write_compressed(tag: &CompoundTag) -> Result<Vec<u8>, String> {
    Ok(gzip_compress(&write(tag)?))
}

/// NbtIo.readCompressed.
pub fn read_compressed(data: &[u8], accounter: &mut NbtAccounter) -> Result<CompoundTag, String> {
    let raw = gzip_decompress(data)?;
    read(&raw, accounter)
}

/// NbtIo.read(Path): None when the file does not exist,
/// unlimitedHeap accounter.
pub fn read_path(file: &Path) -> Result<Option<CompoundTag>, String> {
    if !file.exists() {
        return Ok(None);
    }
    let data = std::fs::read(file).map_err(|e| format!("read {}: {e}", file.display()))?;
    Ok(Some(read(&data, &mut NbtAccounter::unlimited_heap())?))
}

/// NbtIo.readCompressed(Path, accounter).
pub fn read_compressed_path(
    file: &Path,
    accounter: &mut NbtAccounter,
) -> Result<CompoundTag, String> {
    let data = std::fs::read(file).map_err(|e| format!("read {}: {e}", file.display()))?;
    read_compressed(&data, accounter)
}
